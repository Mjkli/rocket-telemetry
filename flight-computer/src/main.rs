
use std::time::Instant;

use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::gpio::{PinDriver};
use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::units::Hertz;
use esp_idf_hal::uart::{UartDriver, config::Config};
use esp_idf_hal::io::Write as ioWrite;

use mpu6050::Mpu6050;
use bmp280_ehal::{BMP280, Control, Oversampling, PowerMode};
use embedded_hal::blocking::i2c::{Write, WriteRead};
use shared_bus::BusManagerSimple;

use protocol::telemetry_data::{FlightState, TelemetryData};

use nalgebra::{Vector3};
use libm::{atan2, sqrt};

const TIME_RATE: u32 = 150;
const BMP_CALIBRATION_SAMPLES: usize = 10;
const REFERENCE_ALTITUDE_MSL: f64 = 26.0; // Launch-site elevation above mean sea level, in meters ( Need to add the size of the rocket when that gets built)


fn calculate_altitude(p: f64, reference_pressure: f64) -> f64 {
    let center = p / reference_pressure;
    let alt = 44330.77 * (1.0 - (center.powf(0.190263)));
    (alt * 1000.0).round() / 1000.0
}

fn read_bmp_readings<I2C>(bmp: &mut BMP280<I2C>) -> (f64, f64)
where
    I2C: WriteRead,
{
    let temperature = bmp.temp();
    let pressure = bmp.pressure();
    (pressure, temperature)
}

fn get_roll_angle(acc_vec: Vector3<f32>) -> f64 {
    atan2(acc_vec.y as f64, sqrt((acc_vec.x as f64).powi(2) + (acc_vec.z as f64).powi(2)))
}

fn get_pitch_angle(acc_vec: Vector3<f32>) -> f64 {
    atan2(-acc_vec.x as f64, sqrt((acc_vec.y as f64).powi(2) + (acc_vec.z as f64).powi(2)))
}


fn calibrate_accel<I, E>(mpu: &mut Mpu6050<I>, samples: usize) -> (Vector3<f32>, Vector3<f32>)
where
    I: Write<Error = E> + WriteRead<Error = E>,
    E: core::fmt::Debug,
{
    let mut sum = Vector3::new(0.0f32, 0.0, 0.0);
    let mut sample_data: Vec<Vector3<f32>> = Vec::with_capacity(samples);
    for _ in 0..samples {
        let a = mpu.get_acc().unwrap();
        sample_data.push(a);
        sum += a;
        FreeRtos::delay_ms(1);
    }
    let mean = sum / samples as f32;

    let var_sum = sample_data.iter().fold(Vector3::new(0.0f32, 0.0, 0.0), |acc, &sample| {
        let diff = sample - mean;
        acc + Vector3::new(diff.x.powi(2), diff.y.powi(2), diff.z.powi(2))
    });

   ( mean, var_sum / (samples - 1) as f32)

}

fn calibrate_accel_angles<I, E>(mpu: &mut Mpu6050<I>, samples: usize) -> (f64, f64)
where
    I: Write<Error = E> + WriteRead<Error = E>,
    E: core::fmt::Debug,
{
    let mut roll_samples = Vec::with_capacity(samples);
    let mut pitch_samples = Vec::with_capacity(samples);

    for _ in 0..samples {
        let a = mpu.get_acc().unwrap();
        roll_samples.push(get_roll_angle(a));
        pitch_samples.push(get_pitch_angle(a));
        FreeRtos::delay_ms(1);
    }
    let roll_mean = roll_samples.iter().sum::<f64>() / samples as f64;
    let pitch_mean = pitch_samples.iter().sum::<f64>() / samples as f64;

    let roll_variance = roll_samples
        .iter()
        .map(|&x| (x - roll_mean).powi(2))
        .sum::<f64>()
        / (samples - 1) as f64;
    
    let pitch_variance = pitch_samples
        .iter()
        .map(|&x| (x - pitch_mean).powi(2))
        .sum::<f64>()
        / (samples - 1) as f64;

    (roll_variance, pitch_variance)
}

fn calibrate_gyro<I, E>(mpu: &mut Mpu6050<I>, samples: usize) -> (Vector3<f32>, Vector3<f32>)
where
    I: Write<Error = E> + WriteRead<Error = E>,
    E: core::fmt::Debug,
{
    let mut sum = Vector3::new(0.0f32, 0.0, 0.0);
    let mut sample_data: Vec<Vector3<f32>> = Vec::with_capacity(samples);
    for _ in 0..samples {
        let a = mpu.get_gyro().unwrap();
        sample_data.push(a);
        sum += a;
        FreeRtos::delay_ms(1);
    }
    let mean = sum / samples as f32;

    let var_sum = sample_data.iter().fold(Vector3::new(0.0f32, 0.0, 0.0), |acc, &sample| {
        let diff = sample - mean;
        acc + Vector3::new(diff.x.powi(2), diff.y.powi(2), diff.z.powi(2))
    });

    (mean, var_sum / (samples - 1) as f32)
}


fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();

    let mut red_led = PinDriver::output(peripherals.pins.gpio0).unwrap();
    red_led.set_high().unwrap();
    let mut green_led = PinDriver::output(peripherals.pins.gpio46).unwrap();

    let sda = peripherals.pins.gpio11;
    let scl = peripherals.pins.gpio12;


    let config = I2cConfig::new().baudrate(Hertz(400_000));
    let i2c = I2cDriver::new(peripherals.i2c0, sda, scl, &config).unwrap();
    
    let bus = BusManagerSimple::new(i2c);

    let uart_config = Config::new()
                    .baudrate(Hertz(9600))
                    .tx_fifo_size(256);

    let mut uart = UartDriver::new(
        peripherals.uart1,
        peripherals.pins.gpio9, // TX
        peripherals.pins.gpio6, // RX
        Option::<esp_idf_hal::gpio::AnyIOPin>::None, // RTS
        Option::<esp_idf_hal::gpio::AnyIOPin>::None, // CTS
        &uart_config,
    ).unwrap();



    let mut mpu = Mpu6050::new(bus.acquire_i2c());
    mpu.init(&mut FreeRtos).unwrap();
    log::info!("Calibrating, keep sensor still...");
    let (gyro_bias, gyro_v) = calibrate_gyro(&mut mpu, 2000); // ~2 seconds at 1ms delay
    let (_accel_bias, _accel_v) = calibrate_accel(&mut mpu, 2000); // ~2 seconds at 1ms delay
    let (r_roll, r_pitch) = calibrate_accel_angles(&mut mpu, 2000); // ~2 seconds at 1ms delay


    red_led.set_low().unwrap();
    green_led.set_high().unwrap();


    let mut bmp = BMP280::new(bus.acquire_i2c()).unwrap();
    bmp.reset();

    bmp.set_control(Control {
        osrs_t: Oversampling::x8,   // temperature oversampling
        osrs_p: Oversampling::x8,   // pressure oversampling
        mode: PowerMode::Normal,
    });

    FreeRtos::delay_ms(100);
    let mut reference_pressure = 0.0;
    for _ in 0..BMP_CALIBRATION_SAMPLES {
        let (pressure, _) = read_bmp_readings(&mut bmp);
        reference_pressure += pressure / 100.0;
        FreeRtos::delay_ms(TIME_RATE);
    }
    reference_pressure /= BMP_CALIBRATION_SAMPLES as f64;

    let mut previous = Instant::now();
    let start = Instant::now();

    // Kalman filter state
    let mut roll_angle = 0.0f64;
    let mut pitch_angle = 0.0f64;
    
    let mut p_roll = 1.0f64; // our sensor uncertainty
    let mut p_pitch = 1.0f64;
    let q_gyro = gyro_v; // sensor variance

    let mut packet_count: u16 = 1;

    loop {
        let raw_gyro = mpu.get_gyro().unwrap();
        let corrected_gyro = Vector3::new(
            raw_gyro.x - gyro_bias.x,
            raw_gyro.y - gyro_bias.y,
            raw_gyro.z - gyro_bias.z,
        );

        
        let now = Instant::now();
        let dt = (now - previous).as_secs_f32();
        previous = now;

        // Predicted Angles
        roll_angle += (corrected_gyro.x as f64) * (dt as f64);
        pitch_angle += (corrected_gyro.y as f64) * (dt as f64);

        // Update the uncertainty
        p_roll += (q_gyro.x as f64) * (dt as f64).powi(2);
        p_pitch += (q_gyro.y as f64) * (dt as f64).powi(2);

        let raw = mpu.get_acc().unwrap();
        let roll = get_roll_angle(raw);
        let pitch = get_pitch_angle(raw);


        // Measurement Update
        let k_roll = p_roll / (p_roll + r_roll);
        let k_pitch = p_pitch / (p_pitch + r_pitch);
        roll_angle += k_roll * (roll - roll_angle);
        pitch_angle += k_pitch * (pitch - pitch_angle);


        p_roll = (1.0 - k_roll) * p_roll;
        p_pitch = (1.0 - k_pitch) * p_pitch;

    
        let (pressure, bmp_temp) = read_bmp_readings(&mut bmp);
        let pressure = pressure / 100.0;
        let altitude =
            REFERENCE_ALTITUDE_MSL + calculate_altitude(pressure, reference_pressure);


        // Log the data
        let sensor_data = TelemetryData {
            roll: roll_angle.to_degrees(),
            pitch: pitch_angle.to_degrees(),
            altitude,
            temperature: bmp_temp,
            flight_state: FlightState::Preflight, // Staying in Preflight for now, will implement state machine later
            count: packet_count,
            time: start.elapsed().as_millis(),
        };

        let encoded_data = protocol::encode(&sensor_data).unwrap();
        packet_count += 1;

        log::info!("Size :: {}", encoded_data.len());

        if let Err(e) = uart.write_all(&encoded_data) {
            log::error!("UART write failed: {:?}", e);
        }
        
        if let Err(e) = uart.wait_tx_done(100) {
            log::error!("UART TX FIFO did not drain in time: {:?}", e);
        }

        // log::info!("Sensor Data :: {:?}", sensor_data);


        FreeRtos::delay_ms(TIME_RATE);
    }
}

#[cfg(test)]
mod tests {
    use super::calculate_altitude;

    #[test]
    fn altitude_is_zero_at_calibrated_pressure() {
        assert_eq!(calculate_altitude(1018.6, 1018.6), 0.0);
    }

    #[test]
    fn pressure_drop_reports_positive_altitude() {
        assert!(calculate_altitude(1000.0, 1018.6) > 0.0);
    }
}
