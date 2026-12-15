from app.services.users import UserService


def list_users():
    return UserService().all()
