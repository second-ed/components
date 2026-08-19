use crate::components::then::Then;

pub trait Component: Sized {
    type Input;
    type Output;
    type Error;

    fn run(&self, input: Self::Input) -> Result<Self::Output, Self::Error>;

    fn then<B>(self, next: B) -> Then<Self, B>
    where
        B: Component<Input = Self::Output>,
    {
        Then::new(self, next)
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use crate::components::{
        component::Component,
        testing_components::{AddOne, Double},
    };
    use test_case::test_case;

    #[test_case(AddOne, 0, Ok(1))]
    #[test_case(AddOne.then(AddOne).then(Double), 0, Ok(4))]
    fn test_component<C>(component: C, input: C::Input, output: Result<C::Output, C::Error>)
    where
        C: Component,
        C::Output: PartialEq + Debug,
        C::Error: PartialEq + Debug,
    {
        assert_eq!(component.run(input), output);
    }
}
