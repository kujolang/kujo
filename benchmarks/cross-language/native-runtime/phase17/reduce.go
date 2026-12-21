package main

import (
	"fmt"
	"os"
	"strconv"
)

func main() {
	n, err := strconv.ParseInt(os.Args[1], 10, 64)
	x, err2 := strconv.ParseInt(os.Args[2], 10, 64)
	if err != nil || err2 != nil || n < 0 || n > 50000000 || x < 0 || x >= 999983 {
		os.Exit(2)
	}
	for i := int64(0); i < n; i++ {
		x = (x*37 + i*5) % 999983
	}
	fmt.Println(x)
}
