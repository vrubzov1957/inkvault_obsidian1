use super::DisplayMap;
use crate::Revision;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DisplayMapKey {
    pub revision: Revision,
    pub reveal_line: usize,
    pub width_px: u32,
    pub font_milli_px: u32,
}

#[derive(Default)]
pub struct DisplayMapCache {
    key: Option<DisplayMapKey>,
    value: Option<DisplayMap>,
}

impl DisplayMapCache {
    pub fn get(&self, key: &DisplayMapKey) -> Option<&DisplayMap> {
        (self.key.as_ref() == Some(key))
            .then_some(self.value.as_ref())
            .flatten()
    }
    pub fn put(&mut self, key: DisplayMapKey, value: DisplayMap) {
        self.key = Some(key);
        self.value = Some(value);
    }
    pub fn invalidate(&mut self) {
        self.key = None;
        self.value = None;
    }
}
