package service

import "example.com/shop/internal/domain"

func Total(o domain.Order) domain.Money {
	return domain.Money{Cents: 100 * int64(len(o.Lines))}
}
