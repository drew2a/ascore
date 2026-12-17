package api

import (
	"example.com/shop/internal/domain"
	"example.com/shop/internal/service"
)

func Place(o domain.Order) domain.Money {
	return service.Total(o)
}
