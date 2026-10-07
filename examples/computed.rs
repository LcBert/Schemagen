use schemagen::{field::Field, schema::Schema, value::Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let first_name = Field::choice(vec!["John", "Alexander"]);
    let last_name = Field::choice(vec!["Philips", "Doe"]);

    // Fill Schema with desired Fields
    let mut schema = Schema::new()
        // .with_seed(12345)
        .add_field("first_name", first_name)
        .add_field("last_name", last_name)
        .add_computed("full_name", |row| {
            let first = match row.get("first_name") {
                Some(Value::Text(s)) => s.as_str(),
                _ => "",
            };
            let last = match row.get("last_name") {
                Some(Value::Text(s)) => s.as_str(),
                _ => "",
            };
            Value::Text(format!("{first} {last}"))
        })
        .add_field("age", Field::range_int(0, 80))
        .add_computed("is_adult", |row| match row.get("age") {
            Some(Value::Int(v)) => {
                if *v < 18 {
                    return Value::Boolean(false);
                } else {
                    return Value::Boolean(true);
                }
            }
            _ => Value::None,
        });

    // Generate json
    let generated = schema.generate_json(10)?;
    print!("{generated}");

    Ok(())
}
