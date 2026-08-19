use crate::components::component::Component;

pub(crate) struct AddOne;

impl Component for AddOne {
    type Input = i64;
    type Output = i64;
    type Error = String;
    fn run(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(input + 1)
    }
}

pub(crate) struct Double;

impl Component for Double {
    type Input = i64;
    type Output = i64;
    type Error = String;
    fn run(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(input * 2)
    }
}

pub(crate) struct Fails;

impl Component for Fails {
    type Input = i64;
    type Output = i64;
    type Error = String;
    fn run(&self, _input: Self::Input) -> Result<Self::Output, Self::Error> {
        Err("failed".to_string())
    }
}
