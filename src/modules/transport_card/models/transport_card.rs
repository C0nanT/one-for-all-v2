use laravel::crypt;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct TransportCard {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub username: String,
    /// The ciphertext. An `Encrypted<String>` would fail the whole list when one value is unreadable.
    #[serde(skip)]
    pub password: String,
    pub card_number: String,
    pub cpf: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TransportCard {
    /// What Tacom tells cards apart by, so a balance only holds while these stay the same.
    pub(crate) fn tacom_identity(&self) -> [&str; 3] {
        [&self.username, &self.card_number, &self.cpf]
    }
}

#[factory(TransportCard)]
pub struct TransportCardFactory;

impl TransportCardFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TransportCard> {
        create!(TransportCard {
            name: fake.name(),
            description: None::<String>,
            username: "usuario.ficticio",
            password: crypt::encrypt_string("senha-ficticia").expect("the application has a key"),
            card_number: "0012345678",
            cpf: "00000000191",
        })
    }
}
