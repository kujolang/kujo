# Kujo benchmark charts

Each PNG compares one pair on one workload. Percent reduction is 100 × (1 − Kujo / comparison), calculated before display rounding. Shorter bars indicate less time or fewer bytes.

| Workload | Comparison | Result | Kujo build | Result | Reduction |
|---|---|---:|---|---:|---:|
| [Total disk usage for 100,000 files](summary.png) | GNU du 9.7 | 146.032 ms | kujo du · 01566fd0 | 85.078 ms | 41.74% less time |
| [List directory sizes across 100,000 files](directories.png) | GNU du 9.7 | 152.178 ms | kujo du · 01566fd0 | 87.943 ms | 42.21% less time |
| [Filter 100,000 CSV rows for even IDs](filter.png) | GNU Awk 5.3.2 | 33.855 ms | kujo awk · 01566fd0 | 5.867 ms | 82.67% less time |
| [Sum values by ID in 100,000 CSV rows](group.png) | GNU Awk 5.3.2 | 45.265 ms | kujo awk · 01566fd0 | 18.521 ms | 59.08% less time |
| [Extract IDs from 100,000 JSON lines](extract.png) | jq 1.8.1 | 149.204 ms | kujo jq · 01566fd0 | 44.824 ms | 69.96% less time |
| [Reshape 100,000 JSON lines into ID/value pairs](construct.png) | jq 1.8.1 | 270.631 ms | kujo jq · 01566fd0 | 52.009 ms | 80.78% less time |
| [Launch a script, print “hello” and exit](hello-node.png) | Node.js 26.12.1 | 135.985 ms | Kujo 1.11.0 | 21.572 ms | 84.14% less time |
| [Launch a script, print “hello” and exit](hello-python.png) | CPython 3.10.5 | 84.899 ms | Kujo 1.11.0 | 21.572 ms | 74.59% less time |
| [Size of the main executable on macOS x64](size-node.png) | Node.js 26.12.1 | 143.13 MiB | Kujo 1.11.0 | 40.05 MiB | 72.02% smaller |
| [Size of the main executable on macOS x64](size-bun.png) | Bun 1.5.0 | 143.73 MiB | Kujo 1.11.0 | 40.05 MiB | 72.14% smaller |

## Linux x64 utility measurements

The first six charts cover every original utility case at 100,000 inputs with file output in the [recorded three-way study](https://github.com/kujolang/kujo/tree/ef331c98a69958f0524406f52851e902e9397602/benchmarks/utility-comparison). The [median data](https://github.com/kujolang/kujo/blob/ef331c98a69958f0524406f52851e902e9397602/benchmarks/utility-comparison/site/public/data.js) compare optimized Kujo subcommands at 01566fd0 with the original programs. The study also tested Blood separately. Its bjq beat Kujo on both of these JSON workloads.

Each median covers 24 warm process launches including startup and writes to a file, excluding file opening and fsync. The harness checked output before timing and sorted disk usage lines to allow traversal order differences. The disk tree has 1,000 directories with 100 distinct 16-byte files and one extra hard link per directory. CSV keys are unique, and the aggregation prints the final key’s sum. The JSON transformation maps each record to `{id,v:.payload.value}`.

## Local macOS x64 measurements on December 27, 2026

Intel Core i7-9750H, macOS 26.6.2. The script charts measure time from Node’s spawnSync call to process exit and captured output on this host. Each process launched fresh with warm filesystem caches. Six practice rounds preceded 30 measured rounds cycling all six launch orders. Every invocation returned zero, printed exactly hello plus a newline and wrote nothing to stderr. The median averages the two central observations. These timings describe startup and a single print on this machine. They cannot predict sustained application throughput or cold starts.

The commands were `kujo run hello.kujo`, `node hello.js` and `python3 hello.py`. Kujo and Python used `print("hello")` and JavaScript used `console.log("hello")`.

Executable sizes use logical bytes divided by 1,048,576. The measurements exclude external libraries, packages and supporting files. Each runtime bundles different features. Kujo and Node came from local installations and Bun from the extracted npm package @oven/bun-darwin-x64@1.5.0. All three files were verified as Mach-O x86_64.

| Executable | Bytes | SHA-256 |
|---|---:|---|
| Kujo | 41994400 | c256eedb7ab6629590de998fa066145ec8ce1f9b758a5350cdea366fc26f3e1b |
| Node.js | 150084144 | 4a1cb2b18065f49938d650eceedf4557a4b5561ab941ab66cb4ab3f4b38c8232 |
| Bun | 150716944 | c446966a6e02f8c630c70668432c847c5a2e1638d0495bcd29ba48db4debba5d |
