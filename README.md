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

## Testing

Run the unit and doc tests with:

```shell
cargo test
```

The ignored live test in `tests/live.rs` exercises write, overwrite, stat,
range reads, empty values, and delete against a real FoundationDB cluster. On
Linux x86_64, the fixture script downloads the checksum-verified FoundationDB
7.3.69 `libfdb_c.x86_64.so`, `fdbserver.x86_64`, and `fdbcli.x86_64` release
artifacts into a temporary directory, starts an isolated single-node memory
cluster on a random loopback port with job-local cluster file, data, and logs,
and runs the ignored test:

```shell
./scripts/test-foundationdb.sh
```

The script exports `FDB_CLIENT_LIB_PATH`, `LD_LIBRARY_PATH`, and
`LIBRARY_PATH` for the job-local client library,
`OPENDAL_FOUNDATIONDB_CONFIG_PATH` for the cluster file, and
`OPENDAL_FOUNDATIONDB_ROOT=opendal-live`. Each `fdbcli` call and the live
test command (900 seconds by default, including compilation) have finite
waits so a lost cluster cannot hang cleanup;
`OPENDAL_FOUNDATIONDB_FDBCLI_TIMEOUT` and `OPENDAL_FOUNDATIONDB_TEST_TIMEOUT`
override the defaults. The script stops the server and removes all temporary
files on exit. It does not use `/etc/foundationdb`, a system service, or
external credentials.

To run the ignored test against another disposable cluster, set
`OPENDAL_FOUNDATIONDB_CONFIG_PATH` to its cluster file and optionally
`OPENDAL_FOUNDATIONDB_ROOT` (defaults to `/`). A FoundationDB 7.3 client
library must be available when building and running tests, either installed
system-wide or through `FDB_CLIENT_LIB_PATH` and `LD_LIBRARY_PATH`.

## Documentation

- [Service configuration and examples](https://opendal.apache.org/services/foundationdb)
- [Rust API documentation](https://docs.rs/opendal-service-foundationdb)
- [Apache OpenDAL documentation](https://opendal.apache.org/docs/)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-foundationdb/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-foundationdb/blob/main/NOTICE).
