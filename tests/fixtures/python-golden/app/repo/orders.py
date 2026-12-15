from app.domain.order import Order
from app.repo.db import connect


class OrderRepository:
    def save(self, order: Order):
        connect()

    def count(self):
        return connect() and 0
