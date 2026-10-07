use schemagen::{field::Field, generators::uuid_gen::UuidVersion, schema::Schema};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Define all Fields for the generator
    let sequential = Field::sequential(1, 1);

    let sequential_float = Field::sequential_float(0.5, 0.5, Some(2));

    let range_int = Field::range_int(1, 100);

    let range_float = Field::range_float(1.0, 100.0, Some(2));

    let gaussian_int = Field::gaussian_int(5.0, 2.0);

    let gaussian_float = Field::gaussian_float(5.0, 2.0, Some(2));

    let exponential = Field::exponential(10.0, Some(2));

    let poisson_int = Field::poisson_int(100.0);

    let pattern = Field::pattern("PRD-####-????")
        .add_entry('#', vec!['1'..='9'])
        .add_entry('?', vec!['a'..='z', 'A'..='Z']);

    let choice = Field::choice(vec!["Prod1", "Prod2", "Prod3", "Prod4", "Prod5"]);

    let check = Field::check();

    let uuid_v4 = Field::uuid(UuidVersion::V4);

    let uuid_v7 = Field::uuid(UuidVersion::V7);

    let datetime = Field::datetime(
        "2024-01-01 00:00:00",
        "2024-12-31 23:59:59",
        "%Y-%m-%d %H:%M:%S",
    );

    let date = Field::date("2024-01-01", "2024-12-31");

    let time = Field::time("00:00:00", "23:59:59");

    let optional = Field::optional_value(Field::range_int(1, 100), 0.5);

    let color_rgb = Field::color_rgb();

    let color_hex = Field::color_hex();

    let array = Field::array()
        .add_generator(Field::range_int(1, 10))
        .add_generator(Field::range_float(1.0, 10.0, Some(2)))
        .add_generator(Field::pattern("ABC-##").add_entry('#', vec!['0'..='9']));

    let object = Field::object()
        .add_field("field1", Field::range_int(1, 10))
        .add_field("field2", Field::range_float(1.0, 10.0, Some(2)))
        .add_field(
            "field3",
            Field::pattern("ABC-##").add_entry('#', vec!['0'..='9']),
        );

    // Fill Schema with desired Fields
    let mut schema = Schema::new()
        // .with_seed(12345)
        .add_field("sequential", sequential)
        .add_field("sequential_float", sequential_float)
        .add_field("int", range_int)
        .add_field("float", range_float)
        .add_field("gaussian_int", gaussian_int)
        .add_field("gaussian_float", gaussian_float)
        .add_field("exponential", exponential)
        .add_field("poisson_int", poisson_int)
        .add_field("pattern", pattern)
        .add_field("choice", choice)
        .add_field("check", check)
        .add_field("uuid_v4", uuid_v4)
        .add_field("uuid_v7", uuid_v7)
        .add_field("datetime", datetime)
        .add_field("date", date)
        .add_field("time", time)
        .add_field("optional", optional)
        .add_field("color_rgb", color_rgb)
        .add_field("color_hex", color_hex)
        .add_field("array", array)
        .add_field("object", object);

    // Generate json
    let generated = schema.generate_json(10)?;
    print!("{generated}");

    // Write jsonl
    // schema.write_jsonl("products", 100)?;

    // Write csv
    // schema.write_csv("products", 100, true)?;

    // Write sql
    // schema.write_sql("table", "products", 100)?;

    Ok(())
}
