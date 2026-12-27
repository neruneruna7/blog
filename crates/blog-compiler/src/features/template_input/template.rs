#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArticleTemplate {
    pub(super) name: String,
    pub(super) contents: String,
}

impl ArticleTemplate {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn contents(&self) -> &str {
        &self.contents
    }
}
