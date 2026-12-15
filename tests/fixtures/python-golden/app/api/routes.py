from app.services import orders
from app.util.log import get_logger

ROUTES = ['/orders']


def place(order):
    get_logger().info('place')
    return orders.place_order(order)
