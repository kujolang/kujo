# Real-World Applications

Paired local application trials, separate from [serious scripting](../serious-scripting/README.md).
The runtime baseline is origin/main 04e4d11ab40f322c7b39bc233a88d9345b6378eb.
The historical db26ce9a script ratios describe another workload and revision.

## Case protocol

Each applications/NN-name directory owns main.kujo and main.py. Run these
from a private scratch directory populated by case.prepare(path,n,c).
n is the dataset size and c the concurrency. case.sizes gives three tiers.
Default protocol is one JSON value on stdout, no stderr and exit 0.
A custom run(path,n,c,command,measure) may drive a service with
measure(command,driver). The driver receives the process and returns
observations. case.validate(path,n,c,result) must reject incorrect output
and side effects independently. Numeric result.metrics fields are secondary
observations. Keep generators, drivers and oracles outside application source.
Only run reviewed local code. These are trusted processes with host access.
