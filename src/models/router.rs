use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Router {
    pub id: i64,
    pub ip_address: String,
    pub name: String,
    pub zabbix_host: Option<String>,
    #[default]
    pub is_active: bool,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Router)]
pub struct RouterFactory;

impl RouterFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Router> {
        create!(Router {
            ip_address: fake.ipv4(),
            name: format!("Router {}", fake.word()),
            zabbix_host: None::<String>,
            is_active: true,
            notes: None::<String>,
        })
    }
}
