use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    /// Names the user in URLs instead of their id; the database picks it.
    #[default]
    pub uuid: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub role: String,
    #[default]
    pub status: String,
    /// The staff member's role; clients have none.
    pub staff_role_id: Option<i64>,
    pub company: Option<String>,
    pub phone: Option<String>,
    pub address1: Option<String>,
    pub address2: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postcode: Option<String>,
    pub country: Option<String>,
    /// The user's own language; `None` follows the site default.
    pub locale: Option<String>,
    #[default]
    pub credit: i64,
    /// A VAT number, GSTIN or similar, printed on the client's invoices.
    pub tax_id: Option<String>,
    /// `valid` or `unverified` once given; `invalid` when a check rejected it.
    #[default]
    pub tax_id_status: String,
    #[default]
    pub tax_exempt: bool,
    pub referred_by: Option<i64>,
    #[serde(skip)]
    pub admin_notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    /// A member of staff with the Administrator role.
    pub fn admin(self) -> Self {
        self.state(|user, _| user.role("admin").staff_role_id(Some(1_i64)))
    }

    /// A member of staff with the given role.
    pub fn staff(self, role_id: i64) -> Self {
        self.state(move |user, _| user.role("admin").staff_role_id(Some(role_id)))
    }
}
