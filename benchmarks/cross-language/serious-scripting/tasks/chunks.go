package main

import (
	"encoding/json"
	"os"
	"strings"
)

func main() {
	raw, err := os.ReadFile("input")
	if err != nil {
		panic(err)
	}
	words := strings.Fields(string(raw))
	result := []string{}
	for i := 0; i < len(words); i += 48 {
		result = append(result, strings.Join(words[i:min(i+64, len(words))], " "))
	}
	if err := json.NewEncoder(os.Stdout).Encode(result); err != nil {
		panic(err)
	}
}
