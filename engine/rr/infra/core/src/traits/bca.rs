pub trait BcaAttestor {
    type Input;
    type Record;
    type Error;

    fn attest(&self, input: Self::Input) -> Result<Self::Record, Self::Error>;

    fn verify(&self, record: &Self::Record) -> Result<bool, Self::Error>;
}
