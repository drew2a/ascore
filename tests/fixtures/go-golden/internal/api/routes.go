package api

import "example.com/shop/internal/config"

func Routes(c config.Config) []string {
	return []string{c.Prefix + "/orders"}
}
