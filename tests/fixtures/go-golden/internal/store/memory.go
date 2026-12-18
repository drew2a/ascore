package store

import "example.com/shop/internal/domain"

type Memory struct {
	Orders []domain.Order
}

func (m *Memory) Put(o domain.Order) error {
	m.Orders = append(m.Orders, o)
	return nil
}
