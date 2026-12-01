
function websocket(addr: string): WebSocket {
  const ws = new WebSocket("ws://" + addr);

  ws.addEventListener("open", () => {
    console.log("connected");
  });
  ws.addEventListener("close", () => {
    console.log("disconnected");
  });
  ws.addEventListener("error", (event) => {
    console.error("WebSocket error:", event);
  });
  ws.addEventListener("message", (event) => {
    console.log("Received:", event.data);
  });

  return ws;
}

export default websocket;
