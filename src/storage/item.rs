use std::sync::{Arc, Weak};

use crate::storage::object::{Object, ToObject};
use crate::{ErrorNM, storage::ttl::SystemTtl};
use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct Item {
    #[serde(skip)]
    object: Weak<Object>,

    pub(crate) value: String,
    pub(crate) ttl: Option<SystemTtl>,
}

impl Item {
    pub(crate) fn new(value: impl Into<String>, ttl: Option<SystemTtl>, object: Weak<Object>) -> Arc<Self> {
        Arc::new(Self { object, value: value.into(), ttl })
    }
    pub fn to_object(&self) -> Result<Arc<Object>, ErrorNM> {
        self.object.upgrade().ok_or(ErrorNM::ObjectNotFound)
    }

    pub fn get_value(&self) -> String {
        self.value.clone()
    }

    pub fn get_ttl(&self) -> Option<SystemTtl> {
        self.ttl.clone()
    }
}

impl ToObject for Arc<Item> {
    fn to_object(&self) -> Result<Arc<Object>, ErrorNM> {
        self.object.upgrade().ok_or(ErrorNM::ObjectNotFound)
    }
}
