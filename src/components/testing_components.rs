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

pub(crate) struct Div {
    denom: f64,
}

impl Div {
    pub(crate) fn new(denom: f64) -> Self {
        Self { denom }
    }
}

impl Component for Div {
    type Input = i64;
    type Output = f64;
    type Error = String;
    fn run(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        if self.denom == 0. {
            Err("ZeroDivisionError".to_string())
        } else {
            Ok(input as f64 / self.denom)
        }
    }
}
