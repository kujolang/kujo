package main

import (
	"encoding/json"
	"os"
	"regexp"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	result := regexp.MustCompile("user=u[0-9]+").FindAllString(string(raw), -1)
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
