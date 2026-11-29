#[derive(Debug, PartialEq, Eq, strum_macros::Display)]
pub enum ErrorNM {
    NoPermissionCreateGroup,
    ObjectNotFound,
    UnhandledError,
    ParentNotExist,
    GroupExists,
    ItemExists,
    InvalidObject,
}
