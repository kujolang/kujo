package main

import (
	"encoding/json"
	"os"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	var data int
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	result := 0
	for i := 2; i <= data; i++ {
		d := 2
		for d*d <= i && i%d != 0 {
			d++
		}
		if d*d > i {
			result++
		}
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
