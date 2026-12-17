package store

import "example.com/shop/internal/domain"

type Store interface {
	Put(o domain.Order) error
}
