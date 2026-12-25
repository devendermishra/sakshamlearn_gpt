const test = require('node:test');
const assert = require('node:assert/strict');
const {sourceViolations, check} = require('../tools/check-architecture.cjs');
test('repository respects the architecture boundaries', () => assert.deepEqual(check(), []));
test('guard rejects a forbidden framework, storage access, or reversed layer import', () => {
  const file = 'crates/saksham-core/src/domain/example.rs';
  for (const source of ['use dioxus::prelude::*;', 'std::fs::read(path)', 'use crate::application::daily;', 'time::OffsetDateTime::now_utc()', 'use std::{fs, collections::BTreeMap};', 'use crate::{application, state::State};']) assert.ok(sourceViolations(file, source).length, source);
  assert.ok(sourceViolations('src/infrastructure/test.rs', 'crate::presentation::save()').length);
  assert.deepEqual(sourceViolations(file, 'use crate::state::State;'), []);
});
