from app.api import routes, users
from app.util.log import get_logger


def main():
    get_logger().info(routes.ROUTES, users.list_users())
