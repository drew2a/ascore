from app.domain.money import Money


def total_price(order):
    from app.services.orders import order_count

    return Money(len(order.lines) + order_count())
