from typing import TYPE_CHECKING

from app.repo.users import UserRepository

if TYPE_CHECKING:
    from app.domain.user import User


class UserService:
    def all(self) -> 'list[User]':
        return UserRepository().all()
