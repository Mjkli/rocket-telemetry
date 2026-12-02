import "./App.css";
import websocket from "../../websocket/src/App.ts";
import React from "react";

const connections = {
  message: websocket("192.168.0.118:8080", null, null),
  stream: websocket("192.168.0.118:8081", null, null),
};

function App() {
  const [isConnected, setIsConnected] = React.useState(
    connections.stream.readyState === WebSocket.OPEN,
  );
  connections.stream.onopen = () => setIsConnected(true);
  connections.stream.onclose = () => setIsConnected(false);

  return (
    <div>{isConnected ? "Connected" : "Disconnected"}</div>
  );
}

export default App;
