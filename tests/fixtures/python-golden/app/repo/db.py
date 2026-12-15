from app.util.config import settings


def connect():
    return settings()['dsn']
