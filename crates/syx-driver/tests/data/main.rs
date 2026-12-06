//! Data integration gates (Codable / ORM / SQL / XML).

mod codable_json_roundtrip;
mod codable_schema_evolution;
mod codable_schema_evolution_surface;
mod orm_bind_compound;
mod orm_mvp;
mod orm_prepare_bind;
mod orm_query;
mod orm_reflect_compound;
mod orm_rusqlite_bind;
mod sql_migrations;
mod sql_mvp;
mod sql_rusqlite;
mod xml_mvp;
mod xml_xpath;
