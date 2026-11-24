# 09-23-2026
Okay, Got my idea of how I want the "protocol" to look like. I dont really think it is a protocol since we are just jumping off the 
backbone of Uart / Serial communication. So I think its just more like an encoding. 
It will be a simple library that encodes a given struct to binary. But we also want to add more validation to the "packet".
A Crc block. This will validate that the data didnt get corrupted in transit. 
And a Cobs encoding. This will help parsing the packet when it is received. Actually just found out about COBs today and its interesting.
To find the end of the packet from a continuous stream, you set a "header" block that defines where the 0x00s are in your encoding. This effectively turns into pointers telling where the 0x00s were. Then you can reconstruct the packet after the fact when you retrive it. 
Pretty smart. 
Hooked up this method to the flight computer TelemtryData struct currently.
I think I would like to add an e2e validation also. So I can track if I had a packet get lost. 

# 09-24-2026
Okay today I think I want to add the e2e validation by adding a counter to the end of the encoding.
So the packet should look something like this:
[counter][cobs header][data][crc, crc]
[u8, u8][cobs header of pointers][packet data][u8,u8]
Okay counter added to packet to be used when decoding. 
This is useful to detect packet drop-out / packet misordering

# 10-10-2026
Working on parsing the stream. I realized i need a way to detect the beginning and end of the packet. SO i need to add a header / footer key u8s.

# 11-23-2026
Had to update the telemetry protocol to keep the encoded length size fixed. So that the ring buffer can parse the correct length.