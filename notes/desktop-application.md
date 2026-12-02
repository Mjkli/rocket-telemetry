# 11-1-2026
Okay now finally I can start working on the application!
First I think i will connect the websocket client and verify data is able to get through the pipeline.
Once I establish I can get the data into the frontend via console log. Then I will create a data store. Mostlikly with zustand. 
Then I can start working on graphics.

# 11-30-2026
Updated the Frontend websocket / App code so that we can stand up multiple websocket clients.
Now that frontend code can connect to the ground station and receive telemetry data!
Now I can start building the Frontend code!

# 12-1-2026
Updating the websocket server to intake a handler map. A string to function map that can be called so that the websocket server can run a function when a message is received.
Also adding an onConnect function. So when the websocket connects to a server it can run a function.