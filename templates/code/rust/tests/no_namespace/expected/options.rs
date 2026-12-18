use super::scope::Scope;

#[repr(transparent)]
#[derive(Clone, Debug, Default)]
pub struct InstrumentationOptions {
    pub scope: Scope,
}
