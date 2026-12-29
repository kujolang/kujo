"""Replay generator and scenario-based acceptance tests."""
import json

sizes = [1, 10, 100]
tools = ["read", "search", "calculate", "filter", "report", "update", "retrieve"]


def scenarios(i):
    calls = [json.dumps({"tool": name, "args": {"key": i % 10}}) for name in tools]
    stop = '{"final":"Done"}'
    invalid = '{"tool":"read","args":{"key":"bad"}}'
    unknown = '{"tool":"email","args":{"key":1}}'
    return [
        calls+[stop], [calls[0], stop], [invalid, calls[2], stop],
        [unknown, calls[1], stop], ["{", calls[-1], stop],
        [invalid]*4, [calls[5]]*11, calls+[stop]
    ][i % 8]


def prepare(path, n, c):
    schema = {"type":"object", "required":["key"], "additionalProperties":False,
              "properties":{"key":{"type":"integer", "minimum":0, "maximum":9}}}
    tape = {"system":"Audit orders", "tools":dict.fromkeys(tools, schema),
            "records":[{"id":i, "amount":3*i+1, "group":i%10} for i in range(100)],
            "documents":[f"Policy {i}" for i in range(10)], "sessions":[]}
    for i in range(n):
        tape["sessions"].append({"request":f"Order {i}", "calls":scenarios(i),
                                 "history":["Previous"] * (512 if i%8 == 7 else 2)})
    (path/"tape.json").write_text(json.dumps(tape))


def validate(path, n, c, result):
    if len(result) != n or json.loads((path/"audit.json").read_text()) != result:
        raise ValueError("audit mismatch")
    for i, item in enumerate(result):
        key = i % 10
        amount = 3*key+1
        values = [str(amount), str(10*amount+1350), str(2*amount), str(100-key),
                  f"Total {14950+key}", str(key), f"Policy {key}"]
        traces = [values, values[:1], ["invalid",values[2]], ["unknown", values[1]],
                  ["malformed",values[6]], ["invalid"]*3, [str(key)]*8, values]
        events = traces[i%8]
        status = {5:"exhausted",6:"limit"}.get(i%8, "Done")
        calls = scenarios(i)[:len(events)+(status=="Done")]
        # Four newest messages plus system. Old 512-turn histories trim immediately.
        tokens = lambda text: (len(text)+3)//4
        history = ["Previous"]*(512 if i%8 == 7 else 2)+[f"Order {i}"]+events
        inputs = sum(3+sum(map(tokens,history[max(0,k-4):k]))
                     for k in range(len(history)-len(events),len(history)-len(events)+len(calls)))
        outputs = sum(map(tokens, calls))
        expected = dict(events=events, retries=sum(e in ("invalid","unknown","malformed")
                        for e in events) - (status=="exhausted"), state=key if i%8 in (0,6,7) else -1,
                        answer=status+": "+events[-1], input=inputs, output=outputs,
                        microcredits=inputs+3*outputs)
        if item != expected:
            raise ValueError(f"session {i} {item} expected {expected}")
