use laravel::hash::Password;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(120))]
    pub full_name: String,

    #[transform(lowercase)]
    #[validate(required, email, max_length(190), unique(User::email))]
    pub email: String,

    #[validate(required, password(min = 8, mixed_case, numbers))]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(190))]
    pub email: String,

    #[validate(required)]
    pub password: Password,
}

/// Body of `refresh-token` and `logout`.
#[laravel::input]
#[validate(anyone)]
pub struct TokenInput {
    #[validate(required, min_length(20), max_length(256))]
    pub refresh_token: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePassword {
    #[validate(required, current_password)]
    pub current_password: Password,

    #[validate(required, password(min = 8, mixed_case, numbers))]
    pub new_password: Password,
}
