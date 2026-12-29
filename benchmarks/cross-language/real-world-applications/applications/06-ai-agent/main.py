import json
from pathlib import Path
from time import perf_counter_ns as clock


def tokens(text):
    return (len(text)+3)//4


def valid(args, schema):
    spec = schema["properties"]["key"]
    return (isinstance(args, dict) and list(args) == schema["required"]
            and type(args["key"]) is int and spec["minimum"] <= args["key"] <= spec["maximum"])


def dispatch(name, key, tape, session):
    rows = tape["records"]
    if name == "read":
        return str(rows[key]["amount"])
    if name == "search":
        return str(sum(r["amount"] for r in rows if r["group"] == key))
    if name == "calculate":
        return str(2*rows[key]["amount"])
    if name == "filter":
        return str(sum(r["id"] >= key for r in rows))
    if name == "report":
        return "Total " + str(key + sum(r["amount"] for r in rows))
    if name == "update":
        session["state"] = key
        return str(key)
    if name == "retrieve":
        return tape["documents"][key]
    raise ValueError(name)


def replay(record, tape, phases):
    history = [dict(role="assistant", content=m) for m in record["history"]]
    history.append(dict(role="user", content=record["request"]))
    session = dict(state=-1, retries=0, events=[], input=0, output=0)
    status = "limit"
    for raw in record["calls"][:8]:
        t = clock()
        history = history[-4:]
        session["input"] += tokens(tape["system"]) + sum(tokens(m["content"]) for m in history)
        session["output"] += tokens(raw)
        phases["context"] += clock()-t
        t = clock()
        try:
            msg = json.loads(raw)
        except ValueError:
            msg = {}
        if "final" in msg:
            status = msg["final"]
            phases["schema"] += clock()-t
            break
        name = msg.get("tool")
        if not name:
            event = "malformed"
        elif name not in tape["tools"]:
            event = "unknown"
        elif not valid(msg.get("args"), tape["tools"][name]):
            event = "invalid"
        else:
            event = None
        phases["schema"] += clock()-t
        if event is None:
            t = clock()
            event = dispatch(name, msg["args"]["key"], tape, session)
            phases["dispatch"] += clock()-t
        elif session["retries"] == 2:
            status = "exhausted"
        else:
            session["retries"] += 1
        session["events"].append(event)
        history.append(dict(role="tool", content=event))
        if status == "exhausted":
            break
    session["answer"] = status + ": " + session["events"][-1]
    session["microcredits"] = session["input"] + 3*session["output"]
    return session


begin = clock()
tape = json.loads(Path("tape.json").read_text())
phases = dict(context=0, schema=0, dispatch=0)
results = [replay(record, tape, phases) for record in tape["sessions"]]
output = json.dumps(results, separators=(",", ":"))
Path("audit.json").write_text(output)
phases["workflow"] = clock()-begin
Path("phases.ns.json").write_text(json.dumps(phases))
print(output)
