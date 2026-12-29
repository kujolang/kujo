"""Optional Track B, one Uvicorn process and FastAPI's synchronous endpoint pool."""

import sqlite3
from contextlib import closing
from pathlib import Path
from typing import Any

import uvicorn
from fastapi import Body, FastAPI, Request
from fastapi.responses import JSONResponse

from main import dispatch

app = FastAPI(docs_url=None, redoc_url=None, openapi_url=None)


@app.get("/health")
def health():
    return {"ok": 1}


@app.post("/stop")
def stop():
    server.should_exit = True
    return {}


@app.get("/summary")
@app.post("/list")
@app.post("/bulk")
@app.post("/stock")
@app.api_route("/stock/{item}", methods=["GET", "PUT", "DELETE"])
def inventory(request: Request, data: Any = Body(default=None)):
    with closing(sqlite3.connect("stock.db", isolation_level=None, timeout=10)) as db:
        db.row_factory = sqlite3.Row
        db.execute("PRAGMA foreign_keys=ON")
        db.execute("PRAGMA synchronous=FULL")
        try:
            code, value = dispatch(db, request.method, request.url.path, data)
        except (TypeError, ValueError, KeyError):
            code, value = 400, {"error": "invalid"}
    return JSONResponse(value, status_code=code)


server = uvicorn.Server(
    uvicorn.Config(
        app,
        host="127.0.0.1",
        port=int(Path("port").read_text()),
        loop="asyncio",
        http="h11",
        ws="none",
        lifespan="off",
        log_level="error",
        access_log=False,
        workers=1,
        proxy_headers=False,
    )
)
server.run()
