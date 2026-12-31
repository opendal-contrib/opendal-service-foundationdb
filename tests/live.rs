// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

use std::env;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use opendal_core::EntryMode;
use opendal_core::ErrorKind;
use opendal_core::Operator;
use opendal_core::Result;
use opendal_service_foundationdb::Foundationdb;
use opendal_testkit::ReadAction;
use opendal_testkit::ReadChecker;
use opendal_testkit::WriteChecker;

fn setting(name: &str) -> String {
    env::var(format!("OPENDAL_FOUNDATIONDB_{name}")).unwrap_or_else(|err| {
        panic!(
            "OPENDAL_FOUNDATIONDB_{name} must be set for the FoundationDB fixture test: {err}; \
             run scripts/test-foundationdb.sh"
        )
    })
}

#[tokio::test]
#[ignore = "requires an isolated FoundationDB cluster and OPENDAL_FOUNDATIONDB_* configuration; run scripts/test-foundationdb.sh"]
async fn real_operator_write_overwrite_stat_range_and_delete() -> Result<()> {
    let config_path = setting("CONFIG_PATH");
    let root = env::var("OPENDAL_FOUNDATIONDB_ROOT").unwrap_or_else(|_| "/".to_string());

    let op = Operator::new(
        Foundationdb::default()
            .config_path(&config_path)
            .root(&root),
    )?;

    let info = op.info();
    let capability = info.capability();
    assert_eq!(info.scheme(), "foundationdb");
    assert!(capability.stat(), "stat must be advertised");
    assert!(capability.read(), "read must be advertised");
    assert!(capability.write(), "write must be advertised");
    assert!(
        capability.write_can_empty(),
        "write_can_empty must be advertised"
    );
    assert!(capability.delete(), "delete must be advertised");
    assert!(
        !capability.create_dir(),
        "create_dir must not be advertised"
    );
    assert!(!capability.list(), "list must not be advertised");
    assert!(!capability.copy(), "copy must not be advertised");
    assert!(!capability.rename(), "rename must not be advertised");

    let root_meta = op.stat("/").await?;
    assert_eq!(root_meta.mode(), EntryMode::DIR);

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock must be after the Unix epoch")
        .as_nanos();
    let prefix = format!("opendal-live-{}-{unique}", std::process::id());
    let path = format!("{prefix}/object.bin");

    assert_eq!(
        op.stat(&path).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    assert_eq!(
        op.read(&path).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );

    let initial = WriteChecker::new(vec![1024, 2048, 317]);
    let initial_len: usize = initial.chunks().iter().map(|chunk| chunk.len()).sum();
    let mut writer = op.writer(&path).await?;
    for chunk in initial.chunks() {
        writer.write(chunk.clone()).await?;
    }
    let written = writer.close().await?;
    assert_eq!(written.mode(), EntryMode::FILE);
    assert_eq!(written.content_length(), initial_len as u64);

    let meta = op.stat(&path).await?;
    assert_eq!(meta.mode(), EntryMode::FILE);
    assert_eq!(meta.content_length(), initial_len as u64);
    let actual = op.read(&path).await?;
    assert_eq!(actual.len(), initial_len, "full read length");
    initial.check(actual.to_bytes().as_ref());

    let mut overwrite = ReadChecker::new(4097);
    let overwrite_data = overwrite.data();
    op.write(&path, overwrite_data.to_vec()).await?;

    let meta = op.stat(&path).await?;
    assert_eq!(meta.mode(), EntryMode::FILE);
    assert_eq!(meta.content_length(), overwrite_data.len() as u64);
    let actual = op.read(&path).await?;
    assert_eq!(
        actual.len(),
        overwrite_data.len(),
        "overwritten read length"
    );
    assert_eq!(actual.to_bytes().as_ref(), overwrite_data.as_ref());

    let reader = op.reader(&path).await?;
    let ranges = [(0, 1), (17, 513), (2048, 1024), (4096, 1), (4097 - 37, 37)];
    let actions: Vec<ReadAction> = ranges
        .iter()
        .map(|&(offset, size)| ReadAction::Read(offset, size))
        .collect();
    overwrite.check(reader.clone(), &actions).await;
    for (offset, size) in ranges {
        let actual = reader.read(offset as u64..(offset + size) as u64).await?;
        assert_eq!(
            actual.len(),
            size,
            "range {offset}..{} must return exact length",
            offset + size
        );
    }

    let empty_path = format!("{prefix}/empty.bin");
    op.write(&empty_path, Vec::<u8>::new()).await?;
    let meta = op.stat(&empty_path).await?;
    assert_eq!(meta.mode(), EntryMode::FILE);
    assert_eq!(meta.content_length(), 0, "empty object length");
    let actual = op.read(&empty_path).await?;
    assert_eq!(actual.len(), 0, "empty object read length");
    op.delete(&empty_path).await?;
    assert_eq!(
        op.stat(&empty_path).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );

    op.delete(&path).await?;
    assert_eq!(
        op.stat(&path).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    assert_eq!(
        op.read(&path).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    Ok(())
}

#[tokio::test]
#[ignore = "requires an isolated FoundationDB cluster and OPENDAL_FOUNDATIONDB_* configuration; run scripts/test-foundationdb.sh"]
async fn repeated_opens_share_process_network() -> Result<()> {
    let config_path = setting("CONFIG_PATH");
    let root = env::var("OPENDAL_FOUNDATIONDB_ROOT").unwrap_or_else(|_| "/".to_string());

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock must be after the Unix epoch")
        .as_nanos();
    let path = format!(
        "opendal-live-repeated-{}-{unique}/object.bin",
        std::process::id()
    );

    let first = Operator::new(
        Foundationdb::default()
            .config_path(&config_path)
            .root(&root),
    )?;
    let second = Operator::new(
        Foundationdb::default()
            .config_path(&config_path)
            .root(&root),
    )?;
    second.write(&path, b"shared-network".to_vec()).await?;
    assert_eq!(
        first.read(&path).await?.to_bytes().as_ref(),
        b"shared-network".as_slice(),
        "concurrently opened operators share the process-wide network"
    );

    drop(first);
    let reopened = Operator::new(
        Foundationdb::default()
            .config_path(&config_path)
            .root(&root),
    )?;
    assert_eq!(
        reopened.read(&path).await?.to_bytes().as_ref(),
        b"shared-network".as_slice(),
        "the network remains available after an operator is dropped"
    );
    reopened.delete(&path).await?;
    assert_eq!(
        reopened.stat(&path).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    Ok(())
}
