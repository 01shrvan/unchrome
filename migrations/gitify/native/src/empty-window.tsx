import { render } from "@gpuix/react";

function EmptyWindow() {
  return <div style={{ width: "100%", height: "100%", backgroundColor: "#0d1117" }} />;
}

render(<EmptyWindow />, {
  title: "unchrome empty window",
  width: 500,
  height: 400,
  resizable: false,
});
