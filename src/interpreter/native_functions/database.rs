// File: src/interpreter/native_functions/database.rs
//
// Database access native functions

use crate::interpreter::async_runtime::AsyncRuntime;
use crate::interpreter::database_handle::DatabaseHandle;
use crate::interpreter::{
    connect_postgres_verified_tls, ConnectionPool, DatabaseConnection, DictMap,
    RuntimeSafePostgresClient, Value,
};
use mysql_async::prelude::Queryable;
use postgres::types::{to_sql_checked, IsNull, ToSql, Type};
use postgres::NoTls;
use std::collections::HashMap;
use std::error::Error;
use std::sync::{Arc, Mutex};

#[derive(Debug)]
enum PostgresParameter {
    Text(Arc<String>),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Null,
}

impl ToSql for PostgresParameter {
    fn to_sql(
        &self,
        ty: &Type,
        out: &mut postgres::types::private::BytesMut,
    ) -> Result<IsNull, Box<dyn Error + Sync + Send>> {
        match self {
            Self::Text(value) if String::accepts(ty) => value.as_ref().to_sql(ty, out),
            Self::Integer(value) if *ty == Type::INT8 => value.to_sql(ty, out),
            Self::Integer(value) if *ty == Type::INT4 => i32::try_from(*value)
                .map_err(|_| "PostgreSQL int4 parameter out of range")?
                .to_sql(ty, out),
            Self::Integer(value) if *ty == Type::INT2 => i16::try_from(*value)
                .map_err(|_| "PostgreSQL int2 parameter out of range")?
                .to_sql(ty, out),
            Self::Float(value) if *ty == Type::FLOAT8 => value.to_sql(ty, out),
            Self::Float(value) if *ty == Type::FLOAT4 => (*value as f32).to_sql(ty, out),
            Self::Boolean(value) if *ty == Type::BOOL => value.to_sql(ty, out),
            Self::Null => Ok(IsNull::Yes),
            _ => Err(format!("Kujo PostgreSQL parameter is incompatible with {}", ty).into()),
        }
    }

    fn accepts(_: &Type) -> bool {
        true
    }

    to_sql_checked!();
}

fn postgres_parameters(values: &[Value]) -> Vec<PostgresParameter> {
    values
        .iter()
        .map(|value| match value {
            Value::Str(text) => PostgresParameter::Text(Arc::clone(text)),
            Value::Int(number) => PostgresParameter::Integer(*number),
            Value::Float(number) => PostgresParameter::Float(*number),
            Value::Bool(flag) => PostgresParameter::Boolean(*flag),
            Value::Null => PostgresParameter::Null,
            other => PostgresParameter::Text(Arc::new(format!("{:?}", other))),
        })
        .collect()
}

macro_rules! lock_or_db_error {
    ($mutex:expr, $context:expr) => {
        match $mutex.lock() {
            Ok(guard) => guard,
            Err(_) => return Some(Value::Error(format!("{}: database lock poisoned", $context))),
        }
    };
}

macro_rules! lock_connection_or_error {
    ($mutex:expr, $context:expr) => {
        match $mutex.lock() {
            Ok(guard) => guard,
            Err(error) => {
                return Some(Value::Error(
                    error.message(&format!("{}: database lock poisoned", $context)),
                ))
            }
        }
    };
}

fn sqlite_parameter(value: &Value) -> rusqlite::types::ToSqlOutput<'_> {
    use rusqlite::types::{ToSqlOutput, ValueRef};

    match value {
        Value::Str(text) => ToSqlOutput::Borrowed(ValueRef::Text(text.as_bytes())),
        Value::Int(number) => (*number).into(),
        Value::Float(number) => (*number).into(),
        Value::Bool(flag) => (*flag).into(),
        Value::Null => ToSqlOutput::Borrowed(ValueRef::Null),
        other => ToSqlOutput::Owned(format!("{other:?}").into()),
    }
}

fn map_sqlite_value(value: rusqlite::types::ValueRef<'_>) -> Result<Value, std::str::Utf8Error> {
    use rusqlite::types::ValueRef;

    Ok(match value {
        ValueRef::Integer(number) => Value::Int(number),
        ValueRef::Real(number) => Value::Float(number),
        ValueRef::Text(text) => Value::Str(Arc::new(std::str::from_utf8(text)?.to_owned())),
        ValueRef::Null => Value::Null,
        ValueRef::Blob(_) => Value::Str(Arc::new("[blob]".to_string())),
    })
}

fn map_mysql_value(value: mysql_async::Value) -> Value {
    match value {
        mysql_async::Value::NULL => Value::Null,
        mysql_async::Value::Bytes(bytes) => {
            String::from_utf8(bytes).map(|v| Value::Str(Arc::new(v))).unwrap_or(Value::Null)
        }
        mysql_async::Value::Int(number) => Value::Int(number),
        mysql_async::Value::UInt(number) => i64::try_from(number)
            .map(Value::Int)
            .unwrap_or_else(|_| Value::Str(Arc::new(number.to_string()))),
        mysql_async::Value::Float(number) => Value::Float(f64::from(number)),
        mysql_async::Value::Double(number) => Value::Float(number),
        mysql_async::Value::Date(year, month, day, hour, minute, second, micro) => {
            Value::Str(Arc::new(format!(
                "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:06}",
                year, month, day, hour, minute, second, micro
            )))
        }
        mysql_async::Value::Time(is_negative, days, hours, minutes, seconds, micros) => {
            let sign = if is_negative { "-" } else { "" };
            Value::Str(Arc::new(format!(
                "{}{}d {:02}:{:02}:{:02}.{:06}",
                sign, days, hours, minutes, seconds, micros
            )))
        }
    }
}

fn to_mysql_value(value: &Value) -> mysql_async::Value {
    match value {
        Value::Str(text) => mysql_async::Value::Bytes(text.as_bytes().to_vec()),
        Value::Int(number) => mysql_async::Value::Int(*number),
        Value::Float(number) => mysql_async::Value::Double(*number),
        Value::Bool(flag) => mysql_async::Value::Int(if *flag { 1 } else { 0 }),
        Value::Null => mysql_async::Value::NULL,
        other => mysql_async::Value::Bytes(format!("{:?}", other).as_bytes().to_vec()),
    }
}

// A PostgreSQL statement has one result schema. Share its keys across every
// row and skip failed type probes for the common scalar types.
fn postgres_rows(rows: Vec<postgres::Row>) -> Value {
    let Some(first) = rows.first() else { return Value::Array(Arc::new(Vec::new())) };
    let keys: Vec<Arc<str>> = first.columns().iter().map(|c| Arc::from(c.name())).collect();
    let mut results = Vec::with_capacity(rows.len());
    for row in rows {
        let mut fields = DictMap::with_capacity_and_hasher(keys.len(), Default::default());
        for (i, key) in keys.iter().enumerate() {
            let value = match *row.columns()[i].type_() {
                Type::INT2 => row.try_get::<_, i16>(i).map(|n| Value::Int(i64::from(n))),
                Type::FLOAT4 => row.try_get::<_, f32>(i).map(|n| Value::Float(f64::from(n))),
                Type::INT4 => row.try_get::<_, i32>(i).map(|n| Value::Int(i64::from(n))),
                Type::INT8 => row.try_get(i).map(Value::Int),
                Type::FLOAT8 => row.try_get(i).map(Value::Float),
                Type::BOOL => row.try_get(i).map(Value::Bool),
                _ => row.try_get::<_, String>(i).map(|s| Value::Str(Arc::new(s))),
            }
            .unwrap_or(Value::Null);
            fields.insert(Arc::clone(key), value);
        }
        results.push(Value::Dict(Arc::new(fields)));
    }
    Value::Array(Arc::new(results))
}

enum PgFailure {
    Handle(String),
    Driver(postgres::Error),
}

fn pg_result(operation: &str, diagnostic: bool, result: Result<Value, PgFailure>) -> Value {
    if !diagnostic {
        let label = if operation == "execute" { "execution" } else { "query" };
        return match result {
            Ok(value) => value,
            Err(PgFailure::Handle(e)) => Value::Error(format!("PostgreSQL {label} error: {e}")),
            Err(PgFailure::Driver(e)) => Value::Error(format!("PostgreSQL {label} error: {e}")),
        };
    }
    let text = |s: &str| Value::Str(Arc::new(s.to_owned()));
    let mut out = DictMap::default();
    out.insert("ok".into(), Value::Bool(result.is_ok()));
    out.insert("operation".into(), text(operation));
    let (phase, code, value) = match result {
        Ok(value) => ("complete", Value::Null, value),
        Err(PgFailure::Handle(_)) => ("handle", Value::Null, Value::Null),
        Err(PgFailure::Driver(e)) => match e.code() {
            Some(code) => ("server", text(code.code()), Value::Null),
            None => ("driver", Value::Null, Value::Null),
        },
    };
    out.insert("phase".into(), text(phase));
    out.insert("sqlstate".into(), code);
    out.insert("value".into(), value);
    Value::Dict(Arc::new(out))
}

#[inline(never)]
pub fn handle(name: &str, arg_values: &[Value]) -> Option<Value> {
    let result = match name {
        "db_connect" => {
            if arg_values.len() > 2 {
                return Some(Value::Error(
                    "db_connect requires database type ('sqlite'|'postgres'|'mysql') and connection string"
                        .to_string(),
                ));
            }

            if let (Some(Value::Str(db_type)), Some(Value::Str(connection_string))) =
                (arg_values.first(), arg_values.get(1))
            {
                let db_type_lower = db_type.to_lowercase();
                match db_type_lower.as_str() {
                    "sqlite" => match rusqlite::Connection::open(connection_string.as_ref()) {
                        Ok(connection) => Value::Database {
                            connection: DatabaseConnection::Sqlite(Arc::new(DatabaseHandle::new(
                                connection,
                            ))),
                            db_type: "sqlite".to_string(),
                            connection_string: connection_string.as_ref().to_string(),
                            in_transaction: Arc::new(Mutex::new(false)),
                        },
                        Err(error) => {
                            Value::Error(format!("Failed to connect to SQLite: {}", error))
                        }
                    },
                    "postgres" | "postgresql" => {
                        match AsyncRuntime::run_runtime_safe_blocking(|| {
                            postgres::Client::connect(connection_string.as_ref(), NoTls)
                        }) {
                            Ok(client) => Value::Database {
                                connection: DatabaseConnection::Postgres(Arc::new(
                                    DatabaseHandle::new(RuntimeSafePostgresClient::new(client)),
                                )),
                                db_type: "postgres".to_string(),
                                connection_string: connection_string.as_ref().to_string(),
                                in_transaction: Arc::new(Mutex::new(false)),
                            },
                            Err(error) => {
                                Value::Error(format!("Failed to connect to PostgreSQL: {}", error))
                            }
                        }
                    }
                    "mysql" => {
                        let opts = match mysql_async::Opts::from_url(connection_string.as_ref()) {
                            Ok(opts) => mysql_async::OptsBuilder::from_opts(opts),
                            Err(error) => {
                                return Some(Value::Error(format!(
                                    "Invalid MySQL connection string: {}",
                                    error
                                )))
                            }
                        };

                        match AsyncRuntime::block_on(async { mysql_async::Conn::new(opts).await }) {
                            Ok(connection) => Value::Database {
                                connection: DatabaseConnection::Mysql(Arc::new(
                                    DatabaseHandle::new(connection),
                                )),
                                db_type: "mysql".to_string(),
                                connection_string: connection_string.as_ref().to_string(),
                                in_transaction: Arc::new(Mutex::new(false)),
                            },
                            Err(error) => {
                                Value::Error(format!("Failed to connect to MySQL: {}", error))
                            }
                        }
                    }
                    _ => Value::Error(format!(
                        "Unsupported database type: {}. Currently supported: 'sqlite', 'postgres'",
                        db_type
                    )),
                }
            } else {
                Value::Error(
                    "db_connect requires database type ('sqlite'|'postgres'|'mysql') and connection string"
                        .to_string(),
                )
            }
        }
        "db_connect_postgres_tls" => {
            if arg_values.len() != 2 {
                Value::Error(
                    "db_connect_postgres_tls requires a PostgreSQL connection string and a public CA PEM bundle"
                        .to_string(),
                )
            } else if let (Some(Value::Str(connection_string)), Some(Value::Str(ca_pem))) =
                (arg_values.first(), arg_values.get(1))
            {
                match connect_postgres_verified_tls(
                    connection_string,
                    ca_pem,
                    std::time::Duration::from_secs(10),
                    30_000,
                ) {
                    Ok(client) => Value::Database {
                        connection: DatabaseConnection::Postgres(Arc::new(DatabaseHandle::new(
                            RuntimeSafePostgresClient::new(client),
                        ))),
                        db_type: "postgres".to_string(),
                        connection_string: connection_string.as_ref().to_string(),
                        in_transaction: Arc::new(Mutex::new(false)),
                    },
                    Err(error) => Value::Error(error),
                }
            } else {
                Value::Error(
                    "db_connect_postgres_tls requires a PostgreSQL connection string and a public CA PEM bundle"
                        .to_string(),
                )
            }
        }
        "db_connect_readonly" => {
            if arg_values.len() != 2 {
                Value::Error(
                    "db_connect_readonly requires database type 'sqlite' and an existing database path"
                        .to_string(),
                )
            } else if let (Some(Value::Str(db_type)), Some(Value::Str(connection_string))) =
                (arg_values.first(), arg_values.get(1))
            {
                if db_type.to_lowercase() != "sqlite" {
                    Value::Error(
                        "db_connect_readonly currently supports only database type 'sqlite'"
                            .to_string(),
                    )
                } else if connection_string.as_ref() == ":memory:" {
                    Value::Error(
                        "db_connect_readonly requires an existing filesystem database path"
                            .to_string(),
                    )
                } else {
                    let database_path = std::path::Path::new(connection_string.as_ref());
                    if !database_path.is_file() {
                        return Some(Value::Error(
                            "db_connect_readonly requires an existing filesystem database path"
                                .to_string(),
                        ));
                    }
                    let wal_path = format!("{}-wal", connection_string.as_ref());
                    if std::fs::metadata(&wal_path)
                        .map(|metadata| metadata.len() > 0)
                        .unwrap_or(false)
                    {
                        return Some(Value::Error(
                            "db_connect_readonly refuses a database with a non-empty WAL; checkpoint it before immutable inspection"
                                .to_string(),
                        ));
                    }
                    let immutable_uri = format!(
                        "file:{}?mode=ro&immutable=1",
                        urlencoding::encode(connection_string.as_ref())
                    );
                    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY
                        | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX
                        | rusqlite::OpenFlags::SQLITE_OPEN_URI;
                    match rusqlite::Connection::open_with_flags(&immutable_uri, flags) {
                        Ok(connection) => Value::Database {
                            connection: DatabaseConnection::Sqlite(Arc::new(DatabaseHandle::new(
                                connection,
                            ))),
                            db_type: "sqlite".to_string(),
                            connection_string: connection_string.as_ref().to_string(),
                            in_transaction: Arc::new(Mutex::new(false)),
                        },
                        Err(error) => Value::Error(format!(
                            "Failed to connect to SQLite read-only: {}",
                            error
                        )),
                    }
                }
            } else {
                Value::Error(
                    "db_connect_readonly requires database type 'sqlite' and an existing database path"
                        .to_string(),
                )
            }
        }

        "db_execute" => {
            let diagnostic = matches!(arg_values, [Value::Database {connection: DatabaseConnection::Postgres(_), ..}, Value::Str(_), Value::Array(_), Value::Str(mode)] if mode.as_str()=="diagnostics");
            if arg_values.len() > 3 && !diagnostic {
                return Some(Value::Error(
                    "db_execute requires 2 or 3 arguments: connection, SQL string, optional params array"
                        .to_string(),
                ));
            }

            if let Some(Value::Database { connection, db_type, .. }) = arg_values.first() {
                if let Some(Value::Str(sql)) = arg_values.get(1) {
                    let params = match arg_values.get(2) {
                        Some(Value::Array(params)) => Some(params.as_slice()),
                        Some(_) => {
                            return Some(Value::Error(
                                "db_execute optional params argument must be an array".to_string(),
                            ));
                        }
                        None => None,
                    };
                    match (connection, db_type.as_str()) {
                        (DatabaseConnection::Sqlite(connection), "sqlite") => {
                            let connection =
                                lock_connection_or_error!(connection, "database.connection");
                            let execute_result = connection.execute(
                                sql.as_ref(),
                                rusqlite::params_from_iter(
                                    params.unwrap_or_default().iter().map(sqlite_parameter),
                                ),
                            );

                            match execute_result {
                                Ok(rows_affected) => Value::Int(rows_affected as i64),
                                Err(error) => {
                                    Value::Error(format!("SQLite execution error: {}", error))
                                }
                            }
                        }
                        (DatabaseConnection::Postgres(client), "postgres") => {
                            let client = Arc::clone(client);
                            let sql = Arc::clone(sql);
                            let postgres_params = if let Some(param_arr) = params {
                                postgres_parameters(param_arr)
                            } else {
                                Vec::new()
                            };
                            let execute_result =
                                AsyncRuntime::run_runtime_safe_blocking(move || {
                                    let mut client = client.lock().map_err(|error| {
                                        PgFailure::Handle(
                                            error.message("PostgreSQL client lock poisoned"),
                                        )
                                    })?;
                                    let params_refs: Vec<&(dyn postgres::types::ToSql + Sync)> =
                                        postgres_params
                                            .iter()
                                            .map(|value| {
                                                value as &(dyn postgres::types::ToSql + Sync)
                                            })
                                            .collect();
                                    client
                                        .execute(sql.as_ref(), params_refs.as_slice())
                                        .map_err(PgFailure::Driver)
                                });

                            pg_result(
                                "execute",
                                diagnostic,
                                execute_result.map(|n| Value::Int(n as i64)),
                            )
                        }
                        (DatabaseConnection::Mysql(connection), "mysql") => {
                            let mut connection =
                                lock_connection_or_error!(connection, "database.connection_mut");
                            let connection = &mut *connection;
                            {
                                let execute_result = if let Some(param_arr) = params {
                                    let mysql_params: Vec<mysql_async::Value> =
                                        param_arr.iter().map(to_mysql_value).collect();
                                    AsyncRuntime::block_on(async {
                                        connection.exec_drop(sql.as_ref(), mysql_params).await
                                    })
                                } else {
                                    AsyncRuntime::block_on(async {
                                        connection.exec_drop(sql.as_ref(), ()).await
                                    })
                                };

                                match execute_result {
                                    Ok(_) => Value::Int(connection.affected_rows() as i64),
                                    Err(error) => {
                                        Value::Error(format!("MySQL execution error: {}", error))
                                    }
                                }
                            }
                        }
                        _ => Value::Error(
                            "Invalid database connection type or database type not yet supported"
                                .to_string(),
                        ),
                    }
                } else {
                    Value::Error("db_execute requires SQL string as second argument".to_string())
                }
            } else {
                Value::Error(
                    "db_execute requires a database connection as first argument".to_string(),
                )
            }
        }

        "db_query" => {
            let diagnostic = matches!(arg_values, [Value::Database {connection: DatabaseConnection::Postgres(_), ..}, Value::Str(_), Value::Array(_), Value::Str(mode)] if mode.as_str()=="diagnostics");
            if arg_values.len() > 3 && !diagnostic {
                return Some(Value::Error(
                    "db_query requires 2 or 3 arguments: connection, SQL string, optional params array"
                        .to_string(),
                ));
            }

            if let Some(Value::Database { connection, db_type, .. }) = arg_values.first() {
                if let Some(Value::Str(sql)) = arg_values.get(1) {
                    let params = match arg_values.get(2) {
                        Some(Value::Array(params)) => Some(params.as_slice()),
                        Some(_) => {
                            return Some(Value::Error(
                                "db_query optional params argument must be an array".to_string(),
                            ));
                        }
                        None => None,
                    };
                    match (connection, db_type.as_str()) {
                        (DatabaseConnection::Sqlite(connection), "sqlite") => {
                            let connection =
                                lock_connection_or_error!(connection, "database.connection");

                            let mut stmt = match connection.prepare(sql.as_ref()) {
                                Ok(statement) => statement,
                                Err(error) => {
                                    return Some(Value::Error(format!(
                                        "SQLite prepare error: {}",
                                        error
                                    )))
                                }
                            };

                            let column_names: Vec<Arc<str>> =
                                stmt.column_names().map(Arc::from).collect();
                            let query_result = stmt.query(rusqlite::params_from_iter(
                                params.unwrap_or_default().iter().map(sqlite_parameter),
                            ));

                            let mut rows = match query_result {
                                Ok(rows) => rows,
                                Err(error) => {
                                    return Some(Value::Error(format!(
                                        "SQLite query error: {}",
                                        error
                                    )))
                                }
                            };

                            let mut results = Vec::new();
                            loop {
                                match rows.next() {
                                    Ok(Some(row)) => {
                                        let mut row_dict = DictMap::default();
                                        for (index, col_name) in column_names.iter().enumerate() {
                                            let value = match row.get_ref(index) {
                                                Ok(value) => map_sqlite_value(value)
                                                    .map_err(|error| error.to_string()),
                                                Err(error) => Err(error.to_string()),
                                            };
                                            match value {
                                                Ok(value) => {
                                                    row_dict.insert(Arc::clone(col_name), value)
                                                }
                                                Err(error) => {
                                                    return Some(Value::Error(format!(
                                                        "SQLite column '{col_name}': {error}"
                                                    )))
                                                }
                                            };
                                        }
                                        results.push(Value::Dict(Arc::new(row_dict)));
                                    }
                                    Ok(None) => break,
                                    Err(error) => {
                                        return Some(Value::Error(format!(
                                            "SQLite row error: {}",
                                            error
                                        )))
                                    }
                                }
                            }

                            Value::Array(Arc::new(results))
                        }
                        (DatabaseConnection::Postgres(client), "postgres") => {
                            let client = Arc::clone(client);
                            let sql = Arc::clone(sql);
                            let postgres_params = if let Some(param_arr) = params {
                                postgres_parameters(param_arr)
                            } else {
                                Vec::new()
                            };
                            let query_result = AsyncRuntime::run_runtime_safe_blocking(move || {
                                let mut client = client.lock().map_err(|error| {
                                    PgFailure::Handle(
                                        error.message("PostgreSQL client lock poisoned"),
                                    )
                                })?;
                                let params_refs: Vec<&(dyn postgres::types::ToSql + Sync)> =
                                    postgres_params
                                        .iter()
                                        .map(|value| value as &(dyn postgres::types::ToSql + Sync))
                                        .collect();
                                client
                                    .query(sql.as_ref(), params_refs.as_slice())
                                    .map_err(PgFailure::Driver)
                            });

                            pg_result("query", diagnostic, query_result.map(postgres_rows))
                        }
                        (DatabaseConnection::Mysql(connection), "mysql") => {
                            let mut connection =
                                lock_connection_or_error!(connection, "database.connection_mut");
                            let connection = &mut *connection;
                            {
                                let query_result: Result<
                                    Vec<mysql_async::Row>,
                                    mysql_async::Error,
                                > = if let Some(param_arr) = params {
                                    let mysql_params: Vec<mysql_async::Value> =
                                        param_arr.iter().map(to_mysql_value).collect();
                                    AsyncRuntime::block_on(async {
                                        connection.exec(sql.as_ref(), mysql_params).await
                                    })
                                } else {
                                    AsyncRuntime::block_on(async {
                                        connection.exec(sql.as_ref(), ()).await
                                    })
                                };

                                match query_result {
                                    Ok(rows) => {
                                        let mut results = Vec::new();
                                        for mut row in rows {
                                            let mut row_dict = DictMap::default();
                                            let columns = row.columns();
                                            for (index, column) in columns.iter().enumerate() {
                                                let col_name = column.name_str().to_string();
                                                let value = row
                                                    .take::<mysql_async::Value, _>(index)
                                                    .map(map_mysql_value)
                                                    .unwrap_or(Value::Null);
                                                row_dict.insert(col_name.into(), value);
                                            }
                                            results.push(Value::Dict(Arc::new(row_dict)));
                                        }
                                        Value::Array(Arc::new(results))
                                    }
                                    Err(error) => {
                                        Value::Error(format!("MySQL query error: {}", error))
                                    }
                                }
                            }
                        }
                        _ => Value::Error(
                            "Invalid database connection type or database type not yet supported"
                                .to_string(),
                        ),
                    }
                } else {
                    Value::Error("db_query requires SQL string as second argument".to_string())
                }
            } else {
                Value::Error(
                    "db_query requires a database connection as first argument".to_string(),
                )
            }
        }

        "db_close" => {
            if arg_values.len() > 1 {
                return Some(Value::Error("db_close requires a database connection".to_string()));
            }

            if let Some(Value::Database { connection, in_transaction, .. }) = arg_values.first() {
                let mut transaction = lock_or_db_error!(in_transaction, "database.in_transaction");
                match connection.close() {
                    Ok(()) => {
                        *transaction = false;
                        Value::Bool(true)
                    }
                    Err(error) => Value::Error(error),
                }
            } else {
                Value::Error("db_close requires a database connection".to_string())
            }
        }

        "db_pool" => {
            if arg_values.len() > 3 {
                return Some(Value::Error(
                    "db_pool requires 2 or 3 arguments: database type, connection string, optional config dict"
                        .to_string(),
                ));
            }

            if let (Some(Value::Str(db_type)), Some(Value::Str(connection_string))) =
                (arg_values.first(), arg_values.get(1))
            {
                let config = match arg_values.get(2) {
                    Some(Value::Dict(config)) => {
                        let mut standard_map = HashMap::new();
                        for (key, value) in config.iter() {
                            standard_map.insert(key.as_ref().to_string(), value.clone());
                        }
                        standard_map
                    }
                    Some(Value::FixedDict { keys, values }) => {
                        let mut standard_map = HashMap::new();
                        for (key, value) in keys.iter().zip(values.iter()) {
                            standard_map.insert(key.as_ref().to_string(), value.clone());
                        }
                        standard_map
                    }
                    Some(_) => {
                        return Some(Value::Error(
                            "db_pool optional config argument must be a dictionary".to_string(),
                        ));
                    }
                    None => HashMap::new(),
                };

                match ConnectionPool::new(
                    db_type.as_ref().to_string(),
                    connection_string.as_ref().to_string(),
                    config,
                ) {
                    Ok(pool) => Value::DatabasePool { pool: Arc::new(pool) },
                    Err(error) => {
                        Value::Error(format!("Failed to create connection pool: {}", error))
                    }
                }
            } else {
                Value::Error("db_pool requires database type and connection string".to_string())
            }
        }

        "db_pool_postgres_tls" => {
            if arg_values.len() != 3 {
                return Some(Value::Error(
                    "db_pool_postgres_tls requires connection string, public CA PEM bundle, and config dictionary"
                        .to_string(),
                ));
            }
            let (Some(Value::Str(connection_string)), Some(Value::Str(ca_pem))) =
                (arg_values.first(), arg_values.get(1))
            else {
                return Some(Value::Error(
                    "db_pool_postgres_tls requires string connection and CA arguments".to_string(),
                ));
            };
            let config = match arg_values.get(2) {
                Some(Value::Dict(config)) => {
                    config.iter().map(|(key, value)| (key.to_string(), value.clone())).collect()
                }
                Some(Value::FixedDict { keys, values }) => keys
                    .iter()
                    .zip(values.iter())
                    .map(|(key, value)| (key.to_string(), value.clone()))
                    .collect(),
                _ => {
                    return Some(Value::Error(
                        "db_pool_postgres_tls config must be a dictionary".to_string(),
                    ))
                }
            };
            match ConnectionPool::new_postgres_tls(
                connection_string.as_ref().to_string(),
                ca_pem.as_ref().to_string(),
                config,
            ) {
                Ok(pool) => Value::DatabasePool { pool: Arc::new(pool) },
                Err(error) => Value::Error(error),
            }
        }

        "db_pool_acquire" => {
            if arg_values.len() > 2 {
                return Some(Value::Error("db_pool_acquire requires a database pool".to_string()));
            }

            if let Some(Value::DatabasePool { pool }) = arg_values.first() {
                let acquired = match arg_values.get(1) {
                    None => pool.acquire(),
                    Some(Value::Int(ms)) if *ms >= 0 => {
                        pool.acquire_for(std::time::Duration::from_millis(*ms as u64))
                    }
                    _ => {
                        return Some(Value::Error(
                            "db_pool_acquire budget must be non-negative integer milliseconds"
                                .into(),
                        ))
                    }
                };
                match acquired {
                    Ok(connection) => Value::Database {
                        connection,
                        db_type: pool.db_type.clone(),
                        connection_string: pool.connection_string.clone(),
                        in_transaction: Arc::new(Mutex::new(false)),
                    },
                    Err(error) => Value::Error(format!("Failed to acquire connection: {}", error)),
                }
            } else {
                Value::Error("db_pool_acquire requires a database pool".to_string())
            }
        }

        "db_pool_release" => {
            if arg_values.len() > 2 {
                return Some(Value::Error(
                    "db_pool_release requires two arguments: database pool and database connection"
                        .to_string(),
                ));
            }

            if let Some(Value::DatabasePool { pool }) = arg_values.first() {
                if let Some(Value::Database { connection, in_transaction, .. }) = arg_values.get(1)
                {
                    let mut transaction =
                        lock_or_db_error!(in_transaction, "database.in_transaction");
                    match pool.release(connection.clone()) {
                        Ok(()) => {
                            *transaction = false;
                            Value::Bool(true)
                        }
                        Err(error) => Value::Error(error),
                    }
                } else {
                    Value::Error(
                        "db_pool_release requires a database connection as second argument"
                            .to_string(),
                    )
                }
            } else {
                Value::Error(
                    "db_pool_release requires a database pool as first argument".to_string(),
                )
            }
        }

        "db_pool_stats" => {
            if arg_values.len() > 1 {
                return Some(Value::Error("db_pool_stats requires a database pool".to_string()));
            }

            if let Some(Value::DatabasePool { pool }) = arg_values.first() {
                let stats = pool.stats();
                let mut dict = DictMap::default();
                for (key, value) in stats {
                    dict.insert(key.into(), Value::Int(value as i64));
                }
                Value::Dict(Arc::new(dict))
            } else {
                Value::Error("db_pool_stats requires a database pool".to_string())
            }
        }

        "db_pool_close" => {
            if arg_values.len() > 1 {
                return Some(Value::Error("db_pool_close requires a database pool".to_string()));
            }

            if let Some(Value::DatabasePool { pool }) = arg_values.first() {
                pool.close();
                Value::Bool(true)
            } else {
                Value::Error("db_pool_close requires a database pool".to_string())
            }
        }

        "db_begin" => {
            if arg_values.len() > 1 {
                return Some(Value::Error(
                    "db_begin requires a database connection as first argument".to_string(),
                ));
            }

            let (connection, db_type, in_transaction) =
                if let Some(Value::Database { connection, db_type, in_transaction, .. }) =
                    arg_values.first()
                {
                    (connection.clone(), db_type.clone(), in_transaction.clone())
                } else {
                    return Some(Value::Error(
                        "db_begin requires a database connection as first argument".to_string(),
                    ));
                };

            let mut in_trans = lock_or_db_error!(in_transaction, "database.in_transaction");
            if let Err(error) = connection.ensure_open() {
                return Some(Value::Error(error));
            }
            if *in_trans {
                return Some(Value::Error(
                    "Transaction already in progress. Commit or rollback first.".to_string(),
                ));
            }

            let result = match (connection, db_type.as_str()) {
                (DatabaseConnection::Sqlite(connection), "sqlite") => {
                    let connection = lock_connection_or_error!(connection, "database.connection");
                    connection
                        .execute("BEGIN TRANSACTION", [])
                        .map(|_| ())
                        .map_err(|e| format!("Failed to begin transaction: {}", e))
                }
                (DatabaseConnection::Postgres(client), "postgres") => {
                    let client = Arc::clone(&client);
                    AsyncRuntime::run_runtime_safe_blocking(move || {
                        let mut client = client
                            .lock()
                            .map_err(|error| error.message("PostgreSQL client lock poisoned"))?;
                        client
                            .execute("BEGIN", &[])
                            .map(|_| ())
                            .map_err(|e| format!("Failed to begin transaction: {}", e))
                    })
                }
                (DatabaseConnection::Mysql(connection), "mysql") => {
                    let mut connection =
                        lock_connection_or_error!(connection, "database.connection_mut");
                    let connection = &mut *connection;
                    AsyncRuntime::block_on(async {
                        connection.query_drop("START TRANSACTION").await
                    })
                    .map(|_| ())
                    .map_err(|e| format!("Failed to begin transaction: {}", e))
                }
                _ => Err("Invalid database connection".to_string()),
            };

            match result {
                Ok(()) => {
                    *in_trans = true;
                    Value::Bool(true)
                }
                Err(error) => Value::Error(error),
            }
        }

        "db_begin_immediate" => {
            if arg_values.len() > 1 {
                return Some(Value::Error(
                    "db_begin_immediate requires a database connection as first argument"
                        .to_string(),
                ));
            }

            let (connection, db_type, in_transaction) =
                if let Some(Value::Database { connection, db_type, in_transaction, .. }) =
                    arg_values.first()
                {
                    (connection.clone(), db_type.clone(), in_transaction.clone())
                } else {
                    return Some(Value::Error(
                        "db_begin_immediate requires a database connection as first argument"
                            .to_string(),
                    ));
                };

            let mut in_trans = lock_or_db_error!(in_transaction, "database.in_transaction");
            if let Err(error) = connection.ensure_open() {
                return Some(Value::Error(error));
            }
            if *in_trans {
                return Some(Value::Error(
                    "Transaction already in progress. Commit or rollback first.".to_string(),
                ));
            }

            let result = match (connection, db_type.as_str()) {
                (DatabaseConnection::Sqlite(connection), "sqlite") => {
                    let connection = lock_connection_or_error!(connection, "database.connection");
                    connection
                        .execute("BEGIN IMMEDIATE", [])
                        .map(|_| ())
                        .map_err(|e| format!("Failed to begin immediate transaction: {}", e))
                }
                _ => Err("db_begin_immediate is only supported for sqlite databases".to_string()),
            };

            if let Err(message) = result {
                return Some(Value::Error(message));
            }

            *in_trans = true;
            Value::Bool(true)
        }

        "db_commit" => match arg_values.first().cloned() {
            _ if arg_values.len() > 1 => Value::Error(
                "db_commit requires a database connection as first argument".to_string(),
            ),
            Some(Value::Database { connection, db_type, in_transaction, .. }) => {
                let mut in_trans = lock_or_db_error!(in_transaction, "database.in_transaction");
                if let Err(error) = connection.ensure_open() {
                    return Some(Value::Error(error));
                }
                if !*in_trans {
                    return Some(Value::Error(
                        "No transaction in progress. Use db_begin() first.".to_string(),
                    ));
                }

                let result = match (connection, db_type.as_str()) {
                    (DatabaseConnection::Sqlite(connection), "sqlite") => {
                        let connection =
                            lock_connection_or_error!(connection, "database.connection");
                        connection
                            .execute("COMMIT", [])
                            .map(|_| ())
                            .map_err(|e| format!("Failed to commit transaction: {}", e))
                    }
                    (DatabaseConnection::Postgres(client), "postgres") => {
                        let client = Arc::clone(&client);
                        AsyncRuntime::run_runtime_safe_blocking(move || {
                            let mut client = client.lock().map_err(|error| {
                                error.message("PostgreSQL client lock poisoned")
                            })?;
                            client
                                .execute("COMMIT", &[])
                                .map(|_| ())
                                .map_err(|e| format!("Failed to commit transaction: {}", e))
                        })
                    }
                    (DatabaseConnection::Mysql(connection), "mysql") => {
                        let mut connection =
                            lock_connection_or_error!(connection, "database.connection_mut");
                        let connection = &mut *connection;
                        AsyncRuntime::block_on(async { connection.query_drop("COMMIT").await })
                            .map(|_| ())
                            .map_err(|e| format!("Failed to commit transaction: {}", e))
                    }
                    _ => Err("Invalid database connection".to_string()),
                };

                match result {
                    Ok(()) => {
                        *in_trans = false;
                        Value::Bool(true)
                    }
                    Err(error) => Value::Error(error),
                }
            }
            _ => Value::Error(
                "db_commit requires a database connection as first argument".to_string(),
            ),
        },

        "db_rollback" => match arg_values.first().cloned() {
            _ if arg_values.len() > 1 => Value::Error(
                "db_rollback requires a database connection as first argument".to_string(),
            ),
            Some(Value::Database { connection, db_type, in_transaction, .. }) => {
                let mut in_trans = lock_or_db_error!(in_transaction, "database.in_transaction");
                if let Err(error) = connection.ensure_open() {
                    return Some(Value::Error(error));
                }
                if !*in_trans {
                    return Some(Value::Error(
                        "No transaction in progress. Use db_begin() first.".to_string(),
                    ));
                }

                let result = match (connection, db_type.as_str()) {
                    (DatabaseConnection::Sqlite(connection), "sqlite") => {
                        let connection =
                            lock_connection_or_error!(connection, "database.connection");
                        connection
                            .execute("ROLLBACK", [])
                            .map(|_| ())
                            .map_err(|e| format!("Failed to rollback transaction: {}", e))
                    }
                    (DatabaseConnection::Postgres(client), "postgres") => {
                        let client = Arc::clone(&client);
                        AsyncRuntime::run_runtime_safe_blocking(move || {
                            let mut client = client.lock().map_err(|error| {
                                error.message("PostgreSQL client lock poisoned")
                            })?;
                            client
                                .execute("ROLLBACK", &[])
                                .map(|_| ())
                                .map_err(|e| format!("Failed to rollback transaction: {}", e))
                        })
                    }
                    (DatabaseConnection::Mysql(connection), "mysql") => {
                        let mut connection =
                            lock_connection_or_error!(connection, "database.connection_mut");
                        let connection = &mut *connection;
                        AsyncRuntime::block_on(async { connection.query_drop("ROLLBACK").await })
                            .map(|_| ())
                            .map_err(|e| format!("Failed to rollback transaction: {}", e))
                    }
                    _ => Err("Invalid database connection".to_string()),
                };

                match result {
                    Ok(()) => {
                        *in_trans = false;
                        Value::Bool(true)
                    }
                    Err(error) => Value::Error(error),
                }
            }
            _ => Value::Error(
                "db_rollback requires a database connection as first argument".to_string(),
            ),
        },

        "db_last_insert_id" => {
            if arg_values.len() > 1 {
                return Some(Value::Error(
                    "db_last_insert_id requires a database connection as first argument"
                        .to_string(),
                ));
            }

            if let Some(Value::Database { connection, db_type, .. }) = arg_values.first() {
                match (connection, db_type.as_str()) {
                    (DatabaseConnection::Sqlite(connection), "sqlite") => {
                        let connection =
                            lock_connection_or_error!(connection, "database.connection");
                        Value::Float(connection.last_insert_rowid() as f64)
                    }
                    (DatabaseConnection::Postgres(client), "postgres") => {
                        let client = Arc::clone(client);
                        match AsyncRuntime::run_runtime_safe_blocking(move || {
                            let mut client = client.lock().map_err(|error| {
                                error.message("PostgreSQL client lock poisoned")
                            })?;
                            client.query("SELECT lastval()", &[]).map_err(|error| error.to_string())
                        }) {
                            Ok(rows) => {
                                if let Some(row) = rows.first() {
                                    let id: i64 = row.get(0);
                                    Value::Int(id)
                                } else {
                                    Value::Error("No last insert ID available".to_string())
                                }
                            }
                            Err(error) => Value::Error(format!(
                                "Failed to get last insert ID: {}. Use RETURNING clause instead.",
                                error
                            )),
                        }
                    }
                    (DatabaseConnection::Mysql(connection), "mysql") => {
                        let mut connection =
                            lock_connection_or_error!(connection, "database.connection_mut");
                        let connection = &mut *connection;
                        match AsyncRuntime::block_on(async {
                            connection.query_first::<u64, _>("SELECT LAST_INSERT_ID()").await
                        }) {
                            Ok(Some(id)) => Value::Int(id as i64),
                            Ok(None) => Value::Error("No last insert ID available".to_string()),
                            Err(error) => {
                                Value::Error(format!("Failed to get last insert ID: {}", error))
                            }
                        }
                    }
                    _ => Value::Error("Invalid database connection".to_string()),
                }
            } else {
                Value::Error(
                    "db_last_insert_id requires a database connection as first argument"
                        .to_string(),
                )
            }
        }

        _ => return None,
    };

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_db_path(file_name: &str) -> String {
        let mut path = std::env::current_dir().expect("current_dir should resolve");
        path.push("tmp");
        path.push("native_db_tests");
        std::fs::create_dir_all(&path).expect("db tmp dir should be created");
        path.push(file_name);
        path.to_string_lossy().to_string()
    }

    fn str_value(value: &str) -> Value {
        Value::Str(Arc::new(value.to_string()))
    }

    #[test]
    fn bundled_sqlite_includes_the_wal_restart_fix() {
        // RUSTSEC-2026-0459 was fixed in upstream SQLite 3.54.0.
        assert!(rusqlite::version_number() >= 3_054_000, "linked SQLite: {}", rusqlite::version());
    }

    #[test]
    fn database_postgres_text_binds_share_storage() {
        let value = Arc::new("界".repeat(350000));
        let params = postgres_parameters(&[Value::Str(value.clone())]);
        assert!(matches!(&params[0],PostgresParameter::Text(text) if Arc::ptr_eq(text,&value)));
        assert!(matches!(postgres_rows(vec![]),Value::Array(rows) if rows.is_empty()));
    }

    #[test]
    fn database_postgres_diagnostics_exclude_error_text() {
        let result = pg_result("query", true, Err(PgFailure::Handle("secret-canary".into())));
        let Value::Dict(fields) = result else { panic!("expected diagnostics") };
        assert_eq!(fields.len(), 5);
        assert!(!format!("{fields:?}").contains("secret-canary"));
        assert!(matches!(fields.get("sqlstate"), Some(Value::Null)));
        assert!(matches!(fields.get("ok"), Some(Value::Bool(false))));
    }

    #[test]
    fn sqlite_queries_borrow_blob_bytes_and_report_invalid_text() {
        let db = handle("db_connect", &[str_value("sqlite"), str_value(":memory:")]).unwrap();
        let values = Value::Array(Arc::new(vec![
            str_value("example"),
            Value::Int(8),
            Value::Float(1.25),
            Value::Bool(true),
            Value::Null,
        ]));
        let output = handle("db_query", &[db.clone(), str_value(
            "SELECT ? AS text, ? AS int, ? AS real, ? AS boolean, ? AS nil, zeroblob(3) AS binary"
        ), values]).unwrap();
        let Value::Array(rows) = output else {
            panic!("query failed: {output:?}");
        };
        let Value::Dict(row) = &rows[0] else {
            panic!("expected a row");
        };
        assert!(matches!(&row["text"], Value::Str(s) if s.as_str() == "example"));
        assert!(matches!(row["int"], Value::Int(8)));
        assert!(matches!(row["real"], Value::Float(1.25)));
        assert!(matches!(row["boolean"], Value::Int(1)));
        assert!(matches!(row["nil"], Value::Null));
        assert!(matches!(&row["binary"], Value::Str(s) if s.as_str() == "[blob]"));

        let invalid =
            handle("db_query", &[db.clone(), str_value("SELECT CAST(x'80' AS TEXT) AS text")])
                .unwrap();
        assert!(
            matches!(invalid, Value::Error(message) if message.contains("SQLite column 'text'") && message.contains("utf-8"))
        );
        let valid = handle("db_query", &[db, str_value("SELECT 1")]).unwrap();
        assert!(matches!(valid, Value::Array(_)));
    }

    #[test]
    fn query_and_execute_reject_non_array_parameters_before_sql() {
        let db = handle("db_connect", &[str_value("sqlite"), str_value(":memory:")]).unwrap();
        for name in ["db_execute", "db_query"] {
            let result =
                handle(name, &[db.clone(), str_value("CREATE TABLE records(value)"), Value::Null])
                    .unwrap();
            assert!(
                matches!(result, Value::Error(message) if message.contains("must be an array"))
            );
        }
        let result = handle("db_execute", &[db, str_value("CREATE TABLE records(value)")]).unwrap();
        assert!(matches!(result, Value::Int(_)));
    }

    #[test]
    fn mysql_scalar_conversion_preserves_fraction_and_large_unsigned_values() {
        assert!(matches!(map_mysql_value(mysql_async::Value::Float(1.25)), Value::Float(1.25)));
        assert!(matches!(map_mysql_value(mysql_async::Value::UInt(7)), Value::Int(7)));
        assert!(matches!(map_mysql_value(mysql_async::Value::UInt(u64::MAX)),
            Value::Str(text) if text.as_str() == "18446744073709551615"));
    }

    #[test]
    fn test_db_connect_execute_query_close_sqlite() {
        let db_path = tmp_db_path("sqlite_basic.db");

        let db = handle("db_connect", &[str_value("sqlite"), str_value(&db_path)]).unwrap();
        assert!(matches!(db, Value::Database { .. }));

        let create_result = handle(
            "db_execute",
            &[
                db.clone(),
                str_value("CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT)"),
            ],
        )
        .unwrap();
        assert!(matches!(create_result, Value::Int(_)));

        let insert_result = handle(
            "db_execute",
            &[
                db.clone(),
                str_value("INSERT INTO users (name) VALUES (?)"),
                Value::Array(Arc::new(vec![str_value("alice")])),
            ],
        )
        .unwrap();
        assert!(matches!(insert_result, Value::Int(1)));

        let query_result = handle(
            "db_query",
            &[db.clone(), str_value("SELECT id AS user_id, name AS user_name FROM users")],
        )
        .unwrap();
        let Value::Array(rows) = query_result else {
            panic!("expected SQLite rows, received {query_result:?}");
        };
        let [Value::Dict(row)] = rows.as_slice() else {
            panic!("expected one SQLite row, received {rows:?}");
        };
        assert_eq!(row.len(), 2);
        assert!(matches!(row.get("user_id"), Some(Value::Int(1))));
        assert!(matches!(row.get("user_name"), Some(Value::Str(name)) if name.as_str() == "alice"));

        let close_result = handle("db_close", &[db]).unwrap();
        assert!(matches!(close_result, Value::Bool(true)));

        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn test_db_connect_readonly_queries_and_denies_writes() {
        let db_path = tmp_db_path("sqlite_readonly.db");
        let _ = std::fs::remove_file(&db_path);
        let writable = handle("db_connect", &[str_value("sqlite"), str_value(&db_path)]).unwrap();
        let created = handle(
            "db_execute",
            &[writable.clone(), str_value("CREATE TABLE facts (value TEXT NOT NULL)")],
        )
        .unwrap();
        assert!(matches!(created, Value::Int(_)));
        let inserted = handle(
            "db_execute",
            &[writable.clone(), str_value("INSERT INTO facts VALUES ('present')")],
        )
        .unwrap();
        assert!(matches!(inserted, Value::Int(1)));
        let _ = handle("db_close", &[writable]).unwrap();

        let readonly =
            handle("db_connect_readonly", &[str_value("sqlite"), str_value(&db_path)]).unwrap();
        assert!(matches!(readonly, Value::Database { .. }));
        assert!(!std::path::Path::new(&format!("{}-wal", db_path)).exists());
        assert!(!std::path::Path::new(&format!("{}-shm", db_path)).exists());
        let queried =
            handle("db_query", &[readonly.clone(), str_value("SELECT value FROM facts")]).unwrap();
        assert!(matches!(queried, Value::Array(rows) if rows.len() == 1));
        let denied = handle(
            "db_execute",
            &[readonly.clone(), str_value("INSERT INTO facts VALUES ('denied')")],
        )
        .unwrap();
        assert!(matches!(denied, Value::Error(message) if message.contains("readonly")));
        let _ = handle("db_close", &[readonly]).unwrap();

        let missing_path = tmp_db_path("sqlite_readonly_missing.db");
        let _ = std::fs::remove_file(&missing_path);
        let missing =
            handle("db_connect_readonly", &[str_value("sqlite"), str_value(&missing_path)])
                .unwrap();
        assert!(
            matches!(missing, Value::Error(message) if message.contains("existing filesystem database path"))
        );
        let unsupported = handle(
            "db_connect_readonly",
            &[str_value("postgres"), str_value("postgres://localhost/example")],
        )
        .unwrap();
        assert!(
            matches!(unsupported, Value::Error(message) if message.contains("only database type 'sqlite'"))
        );

        let wal_path = format!("{}-wal", db_path);
        std::fs::write(&wal_path, b"uncheckpointed").unwrap();
        let active_wal =
            handle("db_connect_readonly", &[str_value("sqlite"), str_value(&db_path)]).unwrap();
        assert!(matches!(active_wal, Value::Error(message) if message.contains("non-empty WAL")));

        let _ = std::fs::remove_file(wal_path);
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn test_db_transaction_begin_commit_and_rollback_sqlite() {
        let db_path = tmp_db_path("sqlite_tx.db");
        let db = handle("db_connect", &[str_value("sqlite"), str_value(&db_path)]).unwrap();

        let _ = handle(
            "db_execute",
            &[
                db.clone(),
                str_value(
                    "CREATE TABLE IF NOT EXISTS tx_items (id INTEGER PRIMARY KEY, value TEXT)",
                ),
            ],
        )
        .unwrap();

        let begin = handle("db_begin", &[db.clone()]).unwrap();
        assert!(matches!(begin, Value::Bool(true)));

        let _ = handle(
            "db_execute",
            &[db.clone(), str_value("INSERT INTO tx_items (value) VALUES ('rollback')")],
        )
        .unwrap();

        let rollback = handle("db_rollback", &[db.clone()]).unwrap();
        assert!(matches!(rollback, Value::Bool(true)));

        let count_after_rollback =
            handle("db_query", &[db.clone(), str_value("SELECT COUNT(*) as count FROM tx_items")])
                .unwrap();
        assert!(matches!(count_after_rollback, Value::Array(rows) if !rows.is_empty()));

        let begin_again = handle("db_begin", &[db.clone()]).unwrap();
        assert!(matches!(begin_again, Value::Bool(true)));

        let _ = handle(
            "db_execute",
            &[db.clone(), str_value("INSERT INTO tx_items (value) VALUES ('commit')")],
        )
        .unwrap();

        let commit = handle("db_commit", &[db.clone()]).unwrap();
        assert!(matches!(commit, Value::Bool(true)));

        let last_id = handle("db_last_insert_id", &[db.clone()]).unwrap();
        assert!(matches!(last_id, Value::Float(_) | Value::Int(_)));

        let close_result = handle("db_close", &[db]).unwrap();
        assert!(matches!(close_result, Value::Bool(true)));

        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn test_db_begin_immediate_sqlite_tracks_transaction_state() {
        let db_path = tmp_db_path("sqlite_immediate_tx.db");
        let db = handle("db_connect", &[str_value("sqlite"), str_value(&db_path)]).unwrap();
        let begun = handle("db_begin_immediate", &[db.clone()]).unwrap();
        assert!(matches!(begun, Value::Bool(true)));
        let begun_again = handle("db_begin_immediate", &[db.clone()]).unwrap();
        assert!(
            matches!(begun_again, Value::Error(message) if message.contains("Transaction already in progress"))
        );
        let created = handle(
            "db_execute",
            &[db.clone(), str_value("CREATE TABLE immediate_items (id INTEGER PRIMARY KEY)")],
        )
        .unwrap();
        assert!(matches!(created, Value::Int(_) | Value::Float(_)));
        let committed = handle("db_commit", &[db.clone()]).unwrap();
        assert!(matches!(committed, Value::Bool(true)));
        let _ = handle("db_close", &[db]).unwrap();
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn test_db_pool_acquire_release_stats_close_sqlite() {
        let db_path = tmp_db_path("sqlite_pool.db");

        let pool = handle("db_pool", &[str_value("sqlite"), str_value(&db_path)]).unwrap();
        assert!(matches!(pool, Value::DatabasePool { .. }));

        let connection = handle("db_pool_acquire", &[pool.clone()]).unwrap();
        assert!(matches!(connection, Value::Database { .. }));

        let release = handle("db_pool_release", &[pool.clone(), connection]).unwrap();
        assert!(matches!(release, Value::Bool(true)));

        let stats = handle("db_pool_stats", &[pool.clone()]).unwrap();
        assert!(matches!(stats, Value::Dict(_)));

        let close = handle("db_pool_close", &[pool]).unwrap();
        assert!(matches!(close, Value::Bool(true)));

        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn test_db_pool_accepts_fixed_dict_optional_config() {
        let db_path = tmp_db_path("sqlite_pool_fixed_dict.db");
        let fixed_config = Value::FixedDict { keys: Arc::new(vec![]), values: vec![].into() };

        let pool = handle("db_pool", &[str_value("sqlite"), str_value(&db_path), fixed_config])
            .expect("db_pool should return a value");
        assert!(matches!(pool, Value::DatabasePool { .. }));

        let close = handle("db_pool_close", &[pool]).expect("db_pool_close should return a value");
        assert!(matches!(close, Value::Bool(true)));

        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn pool_rejects_double_release_and_acquire_after_close() {
        let db_path = tmp_db_path("sqlite_pool_lifecycle.db");
        let pool = handle("db_pool", &[str_value("sqlite"), str_value(&db_path)]).unwrap();
        let connection = handle("db_pool_acquire", &[pool.clone()]).unwrap();
        let first = handle("db_pool_release", &[pool.clone(), connection.clone()]).unwrap();
        assert!(matches!(first, Value::Bool(true)));
        let second = handle("db_pool_release", &[pool.clone(), connection]).unwrap();
        assert!(matches!(second, Value::Error(message) if message.contains("not checked out")));
        assert!(matches!(handle("db_pool_close", &[pool.clone()]), Some(Value::Bool(true))));
        assert!(matches!(
            handle("db_pool_acquire", &[pool]),
            Some(Value::Error(message)) if message.contains("closed")
        ));
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn pool_release_can_unblock_a_concurrent_native_acquire() {
        use std::time::Duration;

        let db_path = tmp_db_path("sqlite_pool_native_concurrency.db");
        let mut config = DictMap::default();
        config.insert("min_connections".into(), Value::Int(0));
        config.insert("max_connections".into(), Value::Int(1));
        config.insert("acquisition_timeout_ms".into(), Value::Int(1_000));
        let pool = handle(
            "db_pool",
            &[str_value("sqlite"), str_value(&db_path), Value::Dict(Arc::new(config))],
        )
        .expect("pool result");
        let first = handle("db_pool_acquire", &[pool.clone()]).expect("first lease");
        let waiting_pool = pool.clone();
        let waiter = std::thread::spawn(move || {
            handle("db_pool_acquire", &[waiting_pool]).expect("waiting lease")
        });
        std::thread::sleep(Duration::from_millis(100));
        assert!(matches!(
            handle("db_pool_release", &[pool.clone(), first]),
            Some(Value::Bool(true))
        ));
        let second = waiter.join().expect("waiter thread");
        assert!(matches!(second, Value::Database { .. }));
        assert!(matches!(
            handle("db_pool_release", &[pool.clone(), second]),
            Some(Value::Bool(true))
        ));
        let _ = handle("db_pool_close", &[pool]);
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn verified_tls_pool_rejects_unknown_config_before_connecting() {
        let mut config = DictMap::default();
        config.insert("surprise".into(), Value::Int(1));
        let result = handle(
            "db_pool_postgres_tls",
            &[
                str_value("postgres://user:password@localhost:5432/app"),
                str_value("not a certificate"),
                Value::Dict(Arc::new(config)),
            ],
        )
        .unwrap();
        assert!(matches!(result, Value::Error(message) if message.contains("unknown pool option")));
    }

    #[test]
    fn verified_tls_pool_rejects_invalid_bounds_before_connecting() {
        let mut config = DictMap::default();
        config.insert("max_connections".into(), Value::Int(0));
        let result = handle(
            "db_pool_postgres_tls",
            &[
                str_value("postgres://user:password@localhost:5432/app"),
                str_value("not a certificate"),
                Value::Dict(Arc::new(config)),
            ],
        )
        .unwrap();
        assert!(matches!(result, Value::Error(message) if message.contains("max_connections")));
    }

    #[test]
    fn pool_capacity_reservation_is_atomic_and_acquisition_is_bounded() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Barrier;
        use std::time::Duration;

        let db_path = tmp_db_path("sqlite_pool_race.db");
        let mut config = HashMap::new();
        config.insert("min_connections".to_string(), Value::Int(0));
        config.insert("max_connections".to_string(), Value::Int(2));
        config.insert("acquisition_timeout_ms".to_string(), Value::Int(100));
        let pool = Arc::new(
            ConnectionPool::new("sqlite".to_string(), db_path.clone(), config)
                .expect("bounded pool"),
        );
        let barrier = Arc::new(Barrier::new(13));
        let successes = Arc::new(AtomicUsize::new(0));
        let peak_total = Arc::new(AtomicUsize::new(0));
        let mut threads = Vec::new();
        for _ in 0..12 {
            let pool = Arc::clone(&pool);
            let barrier = Arc::clone(&barrier);
            let successes = Arc::clone(&successes);
            let peak_total = Arc::clone(&peak_total);
            threads.push(std::thread::spawn(move || {
                barrier.wait();
                if let Ok(connection) = pool.acquire() {
                    successes.fetch_add(1, Ordering::AcqRel);
                    peak_total.fetch_max(pool.stats()["total"], Ordering::AcqRel);
                    std::thread::sleep(Duration::from_millis(150));
                    pool.release(connection).expect("single valid release");
                }
            }));
        }
        barrier.wait();
        for thread in threads {
            thread.join().expect("acquisition worker");
        }
        let stats = pool.stats();
        assert_eq!(successes.load(Ordering::Acquire), 2);
        assert!(peak_total.load(Ordering::Acquire) <= 2);
        assert_eq!(stats["total"], 2);
        assert_eq!(stats["acquire_timeouts"], 10);
        pool.close();
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn postgres_parameter_preserves_scalar_types_and_null() {
        let mut output = postgres::types::private::BytesMut::new();
        let integer = PostgresParameter::Integer(7);
        assert!(matches!(integer.to_sql_checked(&Type::INT8, &mut output), Ok(IsNull::No)));
        assert_eq!(output.as_ref(), 7_i64.to_be_bytes());

        output.clear();
        let small_integer = PostgresParameter::Integer(9);
        assert!(matches!(small_integer.to_sql_checked(&Type::INT4, &mut output), Ok(IsNull::No)));
        assert_eq!(output.as_ref(), 9_i32.to_be_bytes());

        output.clear();
        let boolean = PostgresParameter::Boolean(true);
        assert!(matches!(boolean.to_sql_checked(&Type::BOOL, &mut output), Ok(IsNull::No)));
        assert_eq!(output.as_ref(), &[1]);

        output.clear();
        let null = PostgresParameter::Null;
        assert!(matches!(null.to_sql_checked(&Type::INT8, &mut output), Ok(IsNull::Yes)));
        assert!(output.is_empty());

        let incompatible = PostgresParameter::Text(Arc::new("not-an-integer".to_string()));
        assert!(incompatible.to_sql_checked(&Type::INT8, &mut output).is_err());
    }

    #[test]
    fn test_db_argument_shape_errors() {
        let execute_error = handle("db_execute", &[Value::Int(1)]).unwrap();
        assert!(
            matches!(execute_error, Value::Error(message) if message.contains("db_execute requires a database connection"))
        );

        let query_error = handle("db_query", &[Value::Int(1)]).unwrap();
        assert!(
            matches!(query_error, Value::Error(message) if message.contains("db_query requires a database connection"))
        );

        let begin_error = handle("db_begin", &[Value::Int(1)]).unwrap();
        assert!(
            matches!(begin_error, Value::Error(message) if message.contains("db_begin requires a database connection"))
        );

        let pool_error = handle("db_pool", &[Value::Int(1)]).unwrap();
        assert!(
            matches!(pool_error, Value::Error(message) if message.contains("db_pool requires database type and connection string"))
        );

        let pool_invalid_config =
            handle("db_pool", &[str_value("sqlite"), str_value(":memory:"), Value::Int(3)])
                .unwrap();
        assert!(matches!(
            pool_invalid_config,
            Value::Error(message)
                if message.contains("db_pool optional config argument must be a dictionary")
        ));
    }

    #[test]
    fn postgres_tls_connection_rejects_invalid_material_without_echoing_it() {
        let secret = "postgresql://user:super-secret-value@localhost/postgres";
        let cases = vec![
            handle("db_connect_postgres_tls", &[]).unwrap(),
            handle("db_connect_postgres_tls", &[str_value(secret), str_value("")]).unwrap(),
            handle("db_connect_postgres_tls", &[str_value(secret), str_value("not a certificate")])
                .unwrap(),
            handle(
                "db_connect_postgres_tls",
                &[
                    str_value("host=/tmp user=test"),
                    str_value("-----BEGIN CERTIFICATE-----\ninvalid\n-----END CERTIFICATE-----"),
                ],
            )
            .unwrap(),
        ];
        for result in cases {
            assert!(matches!(result, Value::Error(_)));
            if let Value::Error(message) = result {
                assert!(!message.contains("super-secret-value"));
                assert!(!message.contains("not a certificate"));
                assert!(!message.contains("/tmp"));
            }
        }
    }

    #[test]
    fn test_db_strict_arity_rejects_extra_arguments() {
        let db_connect_extra =
            handle("db_connect", &[str_value("sqlite"), str_value(":memory:"), Value::Int(1)])
                .unwrap();
        assert!(matches!(
            db_connect_extra,
            Value::Error(message)
                if message
                    .contains("db_connect requires database type ('sqlite'|'postgres'|'mysql') and connection string")
        ));

        let postgres_tls_extra = handle(
            "db_connect_postgres_tls",
            &[str_value("host=localhost"), str_value("certificate"), Value::Int(1)],
        )
        .unwrap();
        assert!(matches!(
            postgres_tls_extra,
            Value::Error(message)
                if message.contains("db_connect_postgres_tls requires a PostgreSQL connection string")
        ));

        let db_execute_extra = handle(
            "db_execute",
            &[Value::Int(1), str_value("SELECT 1"), Value::Array(Arc::new(vec![])), Value::Int(99)],
        )
        .unwrap();
        assert!(matches!(
            db_execute_extra,
            Value::Error(message)
                if message.contains("db_execute requires 2 or 3 arguments")
        ));

        let db_query_extra = handle(
            "db_query",
            &[Value::Int(1), str_value("SELECT 1"), Value::Array(Arc::new(vec![])), Value::Int(99)],
        )
        .unwrap();
        assert!(matches!(
            db_query_extra,
            Value::Error(message)
                if message.contains("db_query requires 2 or 3 arguments")
        ));

        let db_pool_extra = handle(
            "db_pool",
            &[
                str_value("sqlite"),
                str_value(":memory:"),
                Value::Dict(Arc::new(DictMap::default())),
                Value::Int(1),
            ],
        )
        .unwrap();
        assert!(matches!(
            db_pool_extra,
            Value::Error(message)
                if message.contains("db_pool requires 2 or 3 arguments")
        ));

        for (name, args, expected) in vec![
            (
                "db_close",
                vec![Value::Int(1), Value::Int(2)],
                "db_close requires a database connection",
            ),
            (
                "db_pool_acquire",
                vec![Value::Int(1), Value::Int(2)],
                "db_pool_acquire requires a database pool",
            ),
            (
                "db_pool_release",
                vec![Value::Int(1), Value::Int(2), Value::Int(3)],
                "db_pool_release requires two arguments",
            ),
            (
                "db_pool_stats",
                vec![Value::Int(1), Value::Int(2)],
                "db_pool_stats requires a database pool",
            ),
            (
                "db_pool_close",
                vec![Value::Int(1), Value::Int(2)],
                "db_pool_close requires a database pool",
            ),
            (
                "db_begin",
                vec![Value::Int(1), Value::Int(2)],
                "db_begin requires a database connection as first argument",
            ),
            (
                "db_commit",
                vec![Value::Int(1), Value::Int(2)],
                "db_commit requires a database connection as first argument",
            ),
            (
                "db_rollback",
                vec![Value::Int(1), Value::Int(2)],
                "db_rollback requires a database connection as first argument",
            ),
            (
                "db_last_insert_id",
                vec![Value::Int(1), Value::Int(2)],
                "db_last_insert_id requires a database connection as first argument",
            ),
        ] {
            let result = handle(name, &args).unwrap();
            assert!(
                matches!(result, Value::Error(ref message) if message.contains(expected)),
                "Expected strict-arity contract for {} to contain '{}', got {:?}",
                name,
                expected,
                result
            );
        }
    }
}
