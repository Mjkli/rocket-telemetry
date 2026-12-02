
type HandlerMap = Map<string, Function>;


function websocket(addr: string, handlers: HandlerMap | null, onConnect: Function | null): WebSocket {
  const ws = new WebSocket("ws://" + addr);

  ws.addEventListener("open", () => {
    console.log("connected");
    if (onConnect) {
      onConnect();
    }
  });
  ws.addEventListener("close", () => {
    console.log("disconnected");
  });
  ws.addEventListener("error", (event) => {
    console.error("WebSocket error:", event);
  });
  ws.addEventListener("message", (event) => {
    const data = JSON.parse(event.data);
    const handler = handlers?.get(data._type);
    if (handler) {
      handler(data.payload);
    }
  });

  return ws;
}

export default websocket;
