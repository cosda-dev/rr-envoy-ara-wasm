pub trait LedgerCommit {
    type Record;

    fn commit(&self, record: &Self::Record);
}
