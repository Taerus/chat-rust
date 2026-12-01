use crate::users::value_objects::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct User {
    id: UserId,
    login: Login,
    display_name: DisplayName,
}

impl User {
    pub fn create(
        login: Login,
        display_name: DisplayName,
    ) -> Self {
        Self { id: UserId::new(), login, display_name }
    }

    pub fn restore(
        id: UserId,
        login: Login,
        display_name: DisplayName,
    ) -> Self {
        Self { id, login, display_name }
    }

    pub fn change_display_name(&mut self, new_name: DisplayName) {
        self.display_name = new_name;
    }

    pub fn into_parts(self) -> (UserId, Login, DisplayName) {
        (self.id, self.login, self.display_name)
    }

    pub fn id(&self) -> UserId {
        self.id
    }

    pub fn login(&self) -> &Login {
        &self.login
    }

    pub fn display_name(&self) -> &DisplayName {
        &self.display_name
    }
}