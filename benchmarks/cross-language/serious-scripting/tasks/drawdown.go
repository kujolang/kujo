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
	var data []int
	if err := json.Unmarshal(raw, &data); err != nil {
		panic(err)
	}
	peak, result := data[0], 0
	for _, price := range data {
		peak = max(peak, price)
		result = max(result, peak-price)
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
