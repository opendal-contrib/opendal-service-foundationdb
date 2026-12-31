# Apache OpenDAL™ FoundationDB Service

[![CI](https://github.com/opendal-contrib/opendal-service-foundationdb/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-foundationdb/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-foundationdb/blob/main/LICENSE)

> **Note:** This project is maintained by the Apache OpenDAL™ PMC as a community-supported out-of-tree component under `opendal-contrib`. It is developed and released independently outside the Apache Software Foundation (ASF) release process. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-foundationdb` provides a key-value storage backend backed by
FoundationDB for applications built with Apache OpenDAL™.


## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-foundationdb
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_foundationdb::{register_foundationdb_service, Foundationdb};

fn build_operator(builder: Foundationdb) -> Result<Operator> {
    Operator::new(builder)
}

fn register_for_uri() {
    register_foundationdb_service(OperatorRegistry::get());
}
```

`register_for_uri` is only needed for scheme-driven construction through
`Operator::from_uri` or `Operator::via_iter`.

Services that send HTTP requests also require an HTTP transport in
`OperationContext`. See the
[`opendal-core` composition example](https://crates.io/crates/opendal-core).

## Documentation

- [Service configuration and examples](https://opendal.apache.org/services/foundationdb)
- [Rust API documentation](https://docs.rs/opendal-service-foundationdb)
- [Apache OpenDAL documentation](https://opendal.apache.org/docs/)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-foundationdb/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-foundationdb/blob/main/NOTICE).
