# 08-31-2026
Starting this document. I have setup the arduino to collect Acceleration / gyro data from the MPU6050, 
and Pressure data from the BMP280. I am able to derive the elevation in meters currently.
I want to start looking into the mathmatical formulas needed to calculate the orientation of the rocket.
Once they are figured out. I will need to combine them as the gyroscope has drift in the data,
to do this I will use a kalman filter.

Once orientation / altitude is established then I will start connecting the RF chip / using the custom protocol.


# 09-01-2026
Okay Got the roll and pitch angles from the accelerometer.
Now I just need to figure out the angles from the gyroscope and then we can use both to figure out true orientation.
Also found a good youtube channel that is explaing everything i need:
https://www.youtube.com/@carbonaeronautics

Later in the day:
Got the gyro calibrated and working properly now. Can almost get orientation from it by calculating the sum of the changes.
Except right now a 90deg rotation on x / y axis only goes to 15. Need to see how to convert the rad/s to deg/s properly as when i just multiply by 57.295779513082
I get even stranger numbers where a 90deg rotation can get to 800

# 09-02-2026
Okay, Was able to figure out how to get the proper degrees from the gyro. I was pretty close!
Now I can see both Pitch / Roll from both gyro and accelerometer. Now I can use a Kalman filter to get
a better appx.

# 09-13-2026
Starting on the Kalman filter now for orientation. Had to swap the mean bias for the gyro to varience calculation.

# 09-15-2026
Okay got the Kalman filter implemented, crudely... But will take it now. Will probably clean it up later,
If i stare at it for a bit. I think now I can start creating the protocol and start connecting to the ground station.

# 09-17-2026
Taking a look at the mpu6050 docs from the lib i am using. There is a get_acc_angels function. I tested this against the calculated kalman filter and found that it was more noisy. I am confident that using the kalman filter angles are better.

# 09-23-2026
Starting to figure out how to connect the RF module ( DX-LR32 ). Need to figure out how to setup both sides.
Got the RF module working! That should be it for the inital part of the flight computer. Just need to structure the data properly to be sent over!
Connected the encoding, Flight computer will send structured data over the RF now.

# 09-24-2026
packet counter update has been updated to the telemetry encoding now.

# 10-29-2026
Had to slow down the loop speed so that the RF module can send the packets without filling up its internal buffer.
I also added a wait until buffer is clear before continuing.


# 11-10-2026
Been having issues with either the Pi receiving invalid frames or the arduino sending invalid frames.
I purchased a logic analyzer and have been trying to see what is happening.
I narrowed it down to the ardunio sending invalid frames.
Now I am just debugging why it is.
Okay! figured out what was happening. Apperantly if you dont setup the proper uart settings in raspberry pis settings.
It takes the baud rate from the clock and not from the defined rate(9600). So I had to run some commands and edit a config file. And it seemed to work.
After fixing that. I had to debug the RF communication.
Now I really understand how the wiring is setup.

# 11-19-2026
Swapped over to my WSL. To pass ardino to WSL:
Powershell Admin:
    usbipd list
    usbipd bind --busid 1-1
    usbipd attach --wsl --busid 1-1
WSL:
    lsusb

# 12-04-2026
Now that I have the basic fligth computer code done and its working. I wanted to start creating my own PCB of it so that it is smaller and lightweight.
I think this would be pretty cool because I can start learning how the hardware portion works. I added the schematics / PCB layouts in the hardware dir of the flight computer.

# 12-13-2026
Want to create my own custom PCB for this flight computer. Never have done that before so trying to et a basic PCB design setup with just an MCU and an led.
Blinking light example. After im confident that will work. Will add the 6050 an 280. The Lora module will be interesting. Since that is complicated itself.
I may just have to have that as a daughter board. We will see for now
found a perfect intro youtube video for piecing everything together: https://www.youtube.com/watch?v=gJNfVbFvQmQ