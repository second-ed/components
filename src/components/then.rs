use crate::components::component::Component;

pub struct Then<A, B> {
    pub first: A,
    pub second: B,
}

impl<A, B> Then<A, B>
where
    A: Component,
    B: Component<Input = A::Output>,
{
    pub fn new(first: A, second: B) -> Self {
        Self { first, second }
    }
}

impl<A, B> Component for Then<A, B>
where
    A: Component,
    B: Component<Input = A::Output>,
{
    type Input = A::Input;
    type Output = B::Output;
    type Error = ThenError<A::Error, B::Error>;

    fn run(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        let output = self.first.run(input).map_err(ThenError::First)?;
        self.second.run(output).map_err(ThenError::Second)
    }
}

#[derive(Debug, PartialEq)]
pub enum ThenError<A, B> {
    First(A),
    Second(B),
}

#[cfg(test)]
mod tests {
    use crate::components::{
        component::Component,
        testing_components::{AddOne, Div, Fails},
        then::{Then, ThenError},
    };
    use test_case::test_case;

    #[test_case(Then::new(AddOne, AddOne), 0, Ok(2) ; "given a valid Then component, when called, then returns Ok with answer")]
    #[test_case(Then::new(Fails, AddOne), 0, Err(ThenError::First("failed".to_string())) ; "given a Then component, when the first component fails, then returns ThenError::First")]
    #[test_case(Then::new(AddOne, Fails), 0, Err(ThenError::Second("failed".to_string())) ; "given a Then component, when the second component fails, then returns ThenError::Second")]
    #[test_case(Then::new(AddOne, Div::new(2.0)), 0, Ok(0.5) ; "given a valid Then component with different output types, when called, then returns Ok with answer")]
    fn test_then<A, B>(
        component: Then<A, B>,
        input: A::Input,
        output: Result<B::Output, ThenError<A::Error, B::Error>>,
    ) where
        A: Component,
        B: Component<Input = A::Output>,
        A::Output: PartialEq + std::fmt::Debug,
        B::Output: PartialEq + std::fmt::Debug,
        A::Error: PartialEq + std::fmt::Debug,
        B::Error: PartialEq + std::fmt::Debug,
    {
        assert_eq!(component.run(input), output);
    }
}
