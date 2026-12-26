//! Role-based access control helpers.

use domain::models::Role;

/// Returns `true` if the given role is allowed to access admin-only resources.
pub fn is_admin(role: &Role) -> bool {
    matches!(role, Role::Admin)
}
