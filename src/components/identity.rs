use std::marker::PhantomData;

use crate::components::component::Component;

pub struct Identity<X>(PhantomData<X>);

impl<X> Identity<X> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<X> Default for Identity<X> {
    fn default() -> Self {
        Self::new()
    }
}

impl<X> Component for Identity<X> {
    type Input = X;
    type Output = X;
    type Error = std::convert::Infallible;

    fn run(&self, input: X) -> Result<X, Self::Error> {
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use std::{convert::Infallible, fmt::Debug};

    use test_case::test_case;

    use crate::components::{component::Component, identity::Identity};

    #[test_case(0, Ok(0))]
    #[test_case(vec!["a"], Ok(vec!["a"]))]
    fn test_identity<X>(input: X, output: Result<X, Infallible>)
    where
        X: Debug + PartialEq,
    {
        assert_eq!(Identity::new().run(input), output);
    }
}
