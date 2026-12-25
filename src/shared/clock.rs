use laravel::time::civil::Date;

/// Today in Brasília, where the household's days begin and end.
pub fn today() -> laravel::Result<Date> {
    Ok(laravel::now().in_tz("America/Sao_Paulo")?.date())
}
