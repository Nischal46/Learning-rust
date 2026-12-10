use dotenv::dotenv;
use sqlx::{pool, postgres::PgPoolOptions};
use std::env;

#[tokio::main]
async fn main() {
    println!("Today we will connect psql with you rust project");

    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("suppose to get database url from env");

    println!("Logging of the env {}", database_url);

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create a pool");

    println!("Finally database connected");

    // let adding_data_in_pg = create_user(
    //     &pool,
    //     "nischalbaniya",
    //     "nischal@gmail.com",
    //     "nepal",
    //     "dhapakhel",
    // )
    // .await;

    // match adding_data_in_pg {
    //     Ok(data) => println!("Logging of the respose from db {}", data),
    //     Err(err) => println!("Oops oops error caught {}", err),
    // }

    //let fetch_customer_from_db = get_customer(&pool, 6).await;

    //match fetch_customer_from_db {
    //    Ok(data) => println!("{:?}", data),
    //    Err(err) => println!("Error caught while fetching customer details: {}", err),
    //}

    let getallcustomers_from_db = get_all_customers(&pool).await;

    let deletedata_from_db = delete_customer(&pool, 7).await;

    match deletedata_from_db {
        Ok(data) => println!("Response getting from db while deleting: {}", data),
        Err(_) => println!("Error occured while deleting of the data"),
    }

    let update_of_customer = update_user(
        &pool,
        3,
        UpdateDetail {
            email: "solodev@gmail.com".to_owned(),
            city: "dhapakhel-chautara".to_owned(),
        },
    )
    .await;
}

//creating of the model for the user
#[derive(sqlx::FromRow, Debug)]
struct Customer {
    customer_id: i32,
    customer_name: String,
    email: String,
    country: String,
    city: String,
}

//function to add the details inside of
async fn create_user(
    pool: &sqlx::PgPool,
    customer_name: &str,
    email: &str,
    country: &str,
    city: &str,
) -> Result<String, sqlx::Error> {
    sqlx::query(
        "INSERT INTO customers (customer_name, email, country, city) VALUES ($1, $2, $3, $4)",
    )
    .bind(customer_name)
    .bind(email)
    .bind(country)
    .bind(city)
    .execute(pool)
    .await?;

    Ok("data added successfully".to_owned())
}

async fn get_customer(pool: &sqlx::PgPool, customer_id: i32) -> Result<Customer, sqlx::Error> {
    println!("Logging id first before appying for db: {}", customer_id);
    let customer = sqlx::query_as::<_, Customer>("SELECT * FROM customers WHERE customer_id = $1")
        .bind(customer_id)
        .fetch_one(pool)
        .await?;

    Ok(customer)
}

async fn get_all_customers(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    let get_all_customers = sqlx::query("SELECT * FROM customers")
        .fetch_all(pool)
        .await?;

    println!(
        "getting all the list of the customer: {:?}",
        get_all_customers
    );

    Ok(())
}

async fn delete_customer(pool: &sqlx::PgPool, customer_id: i32) -> Result<String, sqlx::Error> {
    sqlx::query("DELETE FROM customers where customer_id = $1")
        .bind(customer_id)
        .execute(pool)
        .await?;
    Ok("data deleted successfully".to_owned())
}

#[derive(Debug)]
struct UpdateDetail {
    email: String,
    city: String,
}

async fn update_user(
    pool: &sqlx::PgPool,
    customer_id: i32,
    customer_details: UpdateDetail,
) -> Result<String, sqlx::Error> {
    println!(
        "logging of the updating user decode payload: {:?}",
        customer_details
    );
    sqlx::query("UPDATE FROM customers set email = $1, city = $2 where customer_id = $3")
        .bind(customer_details.email)
        .bind(customer_details.city)
        .bind(customer_id)
        .execute(pool)
        .await?;

    Ok("update the record successfully".to_owned())
}
