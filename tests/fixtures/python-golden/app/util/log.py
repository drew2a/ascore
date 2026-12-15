import logging

from app.util.config import settings


def get_logger():
    settings()
    return logging.getLogger('app')
