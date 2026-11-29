
use protocol::telemetry_data::TELEMETRY_DATA_SIZE;


// Custom Ring buffer implementtation for storing bytes received from the serial port.
/*
    Things i want this implementation to be able to do:
    - avoid the reallocation overhead and element shifting
    - a fixed-size array with read and write indices
    - Lock-free implementations rely on atomic operations to update indices safely without blocking threads

    The first two should be easy to implement. Need to figure out how to implement the lock-free part.
*/


// Going to just focus on the basic structure before thinking about concurrency

/*
    buffer: Main data buffer to store u8s
    write_index: index to write the next incoming u8
    read_index: index to read from next when looking for a frame
    scanned: 
*/
pub struct DataRingBuffer {
    pub buffer: Vec<Option<u8>>,
    write_index: usize,
    read_index: usize,
    scanned: usize,
}

impl DataRingBuffer {
    pub fn new(size: usize) -> Self {
        DataRingBuffer {
            buffer: vec![None; size],
            write_index: 0,
            read_index: 0,
            scanned: 0,
        }
    }
    
    // function to find the distance between the read_index and write_index.
    fn available(&self) -> usize {
        let cap = self.buffer.len();
        if cap == 0 {
            return 0;
        }
        (self.write_index + cap - self.read_index) % cap
    }


    pub fn push(&mut self, data: &[u8]) {
        if self.buffer.is_empty() {
            return;
        }
        for byte in data {
            self.buffer[self.write_index] = Some(*byte);
            self.write_index = (self.write_index + 1) % self.buffer.len();
            if self.write_index == self.read_index {
                self.read_index = (self.read_index + 1) % self.buffer.len();
                self.scanned = 0;
            }
        }
    }

    pub fn pop_frame(&mut self) -> Option<Vec<u8>> {
        // Check to see if the distance from read_index to next 0x00 is TELEMETRY_DATA_SIZE
        let cap = self.buffer.len();
        if cap == 0 {
            return None;
        }
        
        if self.scanned > self.available() {
            self.scanned = 0;
        }
        
        loop {
            while self.scanned < self.available() {
                if self.buffer[(self.read_index + self.scanned) % cap].unwrap() != 0 {
                    self.scanned += 1;
                    continue;
                }
                let n = self.scanned;
                let frame = (n + 1 == TELEMETRY_DATA_SIZE as usize).then(|| {
                    (0..=n).map(|i| self.buffer[(self.read_index + i) % cap].unwrap()).collect()
                });
                self.read_index = (self.read_index + n + 1) % cap;
                self.scanned = 0;
                if let Some(f) = frame {
                    return Some(f);
                }
                break; // bad size: rescan from the new read_index
            }
            if self.scanned >= self.available() {
                return None;
            }
        }
    }


}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ring_buffer() {
        let mut ring_buffer = DataRingBuffer::new(95);
        let encoded_packets: Vec<Vec<u8>> = (1..=3)
            .map(|count| {
                let data = protocol::telemetry_data::TelemetryData {
                    roll: 20.0,
                    pitch: 30.0,
                    altitude: 192.0,
                    temperature: 15.0,
                    flight_state: protocol::telemetry_data::FlightState::Preflight,
                    count,
                };
                protocol::encode(&data).unwrap()
            })
            .collect();

        let mut incoming_stream = Vec::new();
        for packet in &encoded_packets {
            incoming_stream.extend_from_slice(packet);
        }

        let mut decoded_packets: Vec<protocol::telemetry_data::TelemetryData> = Vec::new();
        let mut offset = 0;

        while offset < incoming_stream.len() {
            let chunk_size = (offset % 5 + 1).min(incoming_stream.len() - offset);
            let chunk = &incoming_stream[offset..offset + chunk_size];
            ring_buffer.push(chunk);
            offset += chunk_size;

            while let Some(frame) = ring_buffer.pop_frame() {
                let packet = protocol::decode::<protocol::telemetry_data::TelemetryData>(&frame)
                    .expect("complete encoded packet should decode");
                decoded_packets.push(packet);
            }
        }

        let decoded_counts: Vec<_> = decoded_packets.iter().map(|packet| packet.count).collect();
        assert_eq!(decoded_counts, [1, 2, 3]);
    }
}