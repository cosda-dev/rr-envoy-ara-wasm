pub trait LedgerCommit {
    type Record;
    type Error;

    fn commit(&self, record: &Self::Record) -> Result<(), Self::Error>;
}
