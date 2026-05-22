use crate::error::ReaperError;
use crate::model::SwiftConfig;
use opendal::services::Swift as SwiftBuilder;
use opendal::Operator;

impl From<&SwiftConfig> for SwiftBuilder {
    fn from(value: &SwiftConfig) -> SwiftBuilder {
        let root = value.root.as_deref().unwrap_or("/");

        SwiftBuilder::default()
            .root(root)
            .endpoint(&value.endpoint)
            .container(&value.container)
            .token(&value.token)
    }
}

impl TryInto<Operator> for &SwiftConfig {
    type Error = ReaperError;

    fn try_into(self) -> Result<Operator, Self::Error> {
        let builder = SwiftBuilder::from(self);
        Ok(Operator::new(builder)?.finish())
    }
}
