use crate::models::User;
use crate::repositories::UserRepository;

pub struct AccessService;

impl AccessService {
    /// True when any of the user's roles grants `permission`.
    ///
    /// Permissions are read from the database on every check - never from the token - so a
    /// role change or a disabled account takes effect on the very next request.
    pub async fn allows(user: &User, permission: &str) -> laravel::Result<bool> {
        let user = UserRepository::find_with_access(user.id).await?;

        Ok(user
            .roles
            .iter()
            .any(|role| role.permissions.iter().any(|granted| granted.name == permission)))
    }
}
