#!/usr/bin/env python3
"""agent.py -- an agent drives Kritzel over its standard input: real drawing operations and the undo
history, once as plain JSON-RPC (--agent-json), once as MCP (--agent-mcp)

    cargo build
    python tests/agent.py [--exe target/debug/Kritzel]
"""
import argparse
import json
import os
import queue
import subprocess
import threading
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class Session:
    def __init__(self, exe, mcp):
        (ROOT / "build").mkdir(exist_ok=True)
        args = ["--agent-mcp" if mcp else "--agent-json", "--config", "build/agent-test.ini"]
        self.process = subprocess.Popen([str(exe), *args], cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.replies = queue.Queue()
        self.serial = 0
        self.mcp = mcp
        threading.Thread(target=self.read, daemon=True).start()
        if mcp:
            client = {"name": "kritzel-test", "version": "1"}
            hello = self.request("initialize", {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": client})
            assert hello["protocolVersion"] == "2025-11-25", hello
            self.send({"method": "notifications/initialized", "params": {}})

    def read(self):
        for line in self.process.stdout:
            try:
                self.replies.put(json.loads(line))
            except ValueError:
                self.replies.put(AssertionError(f"not a message of the protocol: {line!r}"))

    def send(self, message):
        self.process.stdin.write((json.dumps({"jsonrpc": "2.0", **message}) + "\n").encode())
        self.process.stdin.flush()

    def request(self, method, params, error=False):
        self.serial += 1
        self.send({"id": self.serial, "method": method, "params": params})
        try:
            reply = self.replies.get(timeout=30)
        except queue.Empty:
            raise AssertionError(f"no reply to {method}; process status {self.process.poll()}")
        if isinstance(reply, Exception):
            raise reply
        assert reply.get("id") == self.serial and ("error" in reply) == error, reply
        return reply["error" if error else "result"]

    def invoke(self, action, data=None, revision=None, error=False):
        params = {"action": action, "input": data or {}}
        if revision is not None:
            params["expectedRevision"] = revision
        if not self.mcp:
            return self.request("actions/execute", params, error=error)
        result = self.request("tools/call", {"name": "jfgui.actions.execute", "arguments": params})
        assert bool(result.get("isError")) == error, result
        return result["structuredContent"]["error" if error else "data"]

    def close(self):
        self.process.stdin.close()
        code = self.process.wait(timeout=30)
        stderr = self.process.stderr.read().decode(errors="replace")
        assert code == 0 and not stderr, (code, stderr)


def scenario(exe, mcp):
    app = Session(exe, mcp)

    def state():
        return app.invoke("image.inspect")["value"]

    def edit(action, data=None):
        return app.invoke(action, data, state()["revision"])

    def pixel(x, y):
        return app.invoke("image.pixel", {"x": x, "y": y})["value"]["argb"]

    try:
        revision = state()["revision"]
        refused = app.invoke("image.layer.remove", {}, revision, error=True)
        assert "unavailable" in json.dumps(refused), refused
        app.invoke("image.layer.fill", {"argb": 0xFF123456}, revision + 99, error=True)
        edit("image.layer.fill", {"argb": 0xFF123456})
        assert pixel(0, 0) == 0xFF123456
        # nothing at all, half a colour, and back
        edit("image.layer.fill", {"argb": 0})
        assert pixel(0, 0) == 0
        edit("image.layer.fill", {"argb": 0x80FF0000})
        assert pixel(0, 0) == 0x80FF0000
        edit("image.undo")
        edit("image.undo")
        assert pixel(0, 0) == 0xFF123456
        edit("image.layer.add")
        edit("image.layer.fill", {"argb": 0xFFC02030})
        assert state()["totalLayers"] == 2
        edit("image.layer.duplicate")
        assert state()["totalLayers"] == 3
        edit("image.layer.remove")
        edit("image.resize", {"width": 37, "height": 23})
        edit("image.rotate.right")
        s = state()
        assert (s["width"], s["height"]) == (23, 37), s
        assert pixel(22, 36) == 0xFFC02030
        edit("image.undo")
        s = state()
        assert (s["width"], s["height"]) == (37, 23), s
        edit("image.redo")
        edit("image.layer.merge")
        assert state()["totalLayers"] == 1
        render = app.invoke("ui.render")
        assert render["resources"][0]["mimeType"] == "image/png"
        print(f"ok   {'MCP' if mcp else 'JSON-RPC'}: layers, pixels, transparency, resize, rotate, history, picture")
    finally:
        app.close()


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--exe", type=Path, default=ROOT / "target" / "debug" / ("Kritzel.exe" if os.name == "nt" else "Kritzel"))
    exe = ap.parse_args().exe.resolve(strict=True)
    for mcp in (False, True):
        scenario(exe, mcp)
