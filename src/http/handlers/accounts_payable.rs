use laravel::head::{self, Head};
use laravel::inertia::{self, Page};

pub async fn index() -> Page {
    head::merge(Head::new().title("Accounts payable"));

    inertia::render("AccountsPayable", ())
}
