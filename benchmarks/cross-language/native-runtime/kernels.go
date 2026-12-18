package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
	"time"
)

var records = []string{"GET /index 200", "GET /search 404", "POST /login 200", "PUT /item 403"}

func arg(pos int) int64 {
	value, err := strconv.ParseInt(os.Args[pos], 10, 64)
	if err != nil {
		panic(err)
	}
	return value
}
func fib(n int64) int64 {
	if n < 2 {
		return n
	}
	return fib(n-1) + fib(n-2)
}
func step(x, i int64) int64 { return (x*13 + i) % 65521 }
func measure(name string, f func() int64) {
	start := time.Now()
	result := f()
	elapsed := time.Since(start).Nanoseconds()
	fmt.Println(name, result, elapsed)
}
func main() {
	passes := arg(1)
	for p := int64(0); p < passes; p++ {
		n, depth, seed, count := arg(2), arg(3), arg(4), arg(5)
		measure("arithmetic", func() int64 {
			x := seed
			for i := int64(0); i < n; i++ {
				x = (x*31 + i) % 1000003
			}
			return x
		})
		measure("recursion", func() int64 { return fib(depth) })
		measure("calls", func() int64 {
			x := seed
			for i := int64(0); i < count; i++ {
				x = step(x, i)
			}
			return x
		})
		measure("arrays", func() int64 {
			a := [8]int64{seed, 1, 2, 3, 4, 5, 6, 7}
			total := int64(0)
			for i := int64(0); i < count; i++ {
				j := i % 8
				a[j] = (a[j] + i) % 65521
				total += a[j]
			}
			return total
		})
		measure("dictionaries", func() int64 {
			keys := []string{"red", "green", "blue", "white"}
			counts := map[string]int64{"red": seed, "green": 1, "blue": 2, "white": 3}
			total := int64(0)
			for i := int64(0); i < count; i++ {
				key := keys[i%4]
				counts[key] = (counts[key] + i) % 65521
				total += counts[key]
			}
			return total
		})
		measure("strings", func() int64 {
			total := seed
			for i := int64(0); i < count; i++ {
				record := records[(i+seed)%4]
				total += int64(len(record))
				if strings.Contains(record, "200") {
					total++
				}
			}
			return total
		})
		measure("json", func() int64 {
			total := seed
			for i := int64(0); i < count; i++ {
				total += int64(len(fmt.Sprintf("[%d,%d,%d]", i, seed, total)))
			}
			return total
		})
		measure("log_report", func() int64 {
			totals := map[string]int64{"200": seed, "404": 0, "403": 0}
			for i := int64(0); i < count; i++ {
				parts := strings.Split(records[i%4], " ")
				totals[parts[2]] += int64(len(parts[1]))
			}
			return totals["200"]*7 + totals["404"]*3 + totals["403"]
		})
	}
}
