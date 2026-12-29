#[tokio::test]
async fn all_exist_in_openapi() {
    let paths = crate::fetch_spec().await;
    let violations: Vec<String> =
        inventory::iter::<squarecloud::EndpointSpec>()
            .filter_map(|spec| {
                crate::check(
                    &paths,
                    &spec.method.as_str().to_ascii_lowercase(),
                    spec.path,
                )
            })
            .collect();

    if !violations.is_empty() {
        panic!(
            "{} contract violation(s):\n  {}",
            violations.len(),
            violations.join("\n  ")
        );
    }
}
