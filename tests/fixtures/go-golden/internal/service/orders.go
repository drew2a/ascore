package service

import (
	"example.com/shop/internal/domain"
	"example.com/shop/internal/store"
)

type Orders struct {
	Store store.Store
}

func (s Orders) Save(o domain.Order) error {
	return s.Store.Put(o)
}
