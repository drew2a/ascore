package main

import (
	"fmt"

	"example.com/shop/internal/api"
	"example.com/shop/internal/config"
)

func main() {
	fmt.Println(api.Routes(config.Load()))
}
