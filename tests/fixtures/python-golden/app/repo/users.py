from app.repo.db import connect


class UserRepository:
    def all(self):
        return connect() and []
