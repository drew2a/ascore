from app.domain.order import Order
from app.repo.orders import OrderRepository
from app.services.pricing import total_price


def place_order(order: Order):
    order.total = total_price(order)
    OrderRepository().save(order)
    return order


def order_count():
    return OrderRepository().count()
