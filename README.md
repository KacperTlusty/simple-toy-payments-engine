# General notes

## Assumptions

### Dispute can be done only on deposit transaction

By reading the instructions, it didn't make sense to allow dispute over the withdrawal, because of how three transactions should work.

Considering following example with chargeback

| tx_id | tx_id| tx_amount | available | held | total | 
| - | - | - | - | - | -|
| deposit |1 | 1.0 | 1.0| 0.0 | 1.0 |
| deposit |2| 2.0 | 3.0| 0.0 | 3.0 |
| withdraw |3| 3.0 | 0.0 | 0.0 | 0.0| 
| dispute  | 3 | - | -3.0 | 3.0 | 0.0 |
| chargeback | 3 | - | -3.0 | 0.0 | -3.0|

To make this work I would need to change exact instructions on both chargeback and dispute, mainly reversing the +/- operations. Second argument that feels natural (specially when comparing to ATM) to me is that to undo invalid withdraw, someone can simply deposit again. Generally I would precise this one with some knowledgable person of the domain.

For that specific reason only deposit events are being stored in the registry.

### Single transaction can have dispute started and closed multiple times

It would make sense to forbid this and I would suggest that, but due to wording I allowed this one.

### Invalid row stops the processing.

Pretty self explanatory, I was supposed to make assumptions that file is whatever it is.

### Always clean state

Also pretty self explanatory.
## Things that I have decided not to include

### Observability

I decided to not include observalibility into the process, usually we want to have OTEL with instrumentation for obvious reason, but I've decided to not include that in this scope.

### CI/CD

Since this is once a time implementation I've decided to skip CI, being happy with having clippy+rustfmt+tests passing locally. Also there is no need for maintaining git history, building changelogs and building binaries or releasing to crates.io.

### Async runtime

I've initially wanted to go for async stream processing, but I've decided not to, to not overcomplicate the solution. Processing events in threads would introduce problems with synchronization, correct users over tasks distribution etc, so I've decided to skip it. We could introduce some typical event based processing with partitioning over client to allow better scalability.

### More sophisticated error handling

I wanted to go for `snafu` or `thiserror` crate to handle errors, but after second thought I've considered that an unnecessary noise for the reviewer. So I've used the `anyhow` crate.

### Docs

Since it was supposed to be binary only, I've decided to not wrap up extra `lib.rs` for adding doctests and extra doc string for correct doc rendering. Usually all public stuff should be documented and a lot of unit tests could be moved to doctests to serve as examples e.g. instead of having one big test for `ClientAccount` (`basic_operations_on_account`) each fn (if made public) could have each own usage showed with `assert_eq!` to deliver both test and example usage.

### Performance tests

Imo there is no reason to introduce sophisiticated measurements of the performance of this assesment, but this is good example of where it would make sence to have it.

## Technical choices

### Integration tests over detailed unit tests

Instead of using multiple code generated test examples for `Registry::apply_transaction` which is the most logic heavy code, I've decided to cover that in integration tests in `tests/compare_files_in_test_cases_dir` which tests. 

### InputRow instead of custom Deserializer

Initially I've declared all possible rows in csv as enum and used internally tagged version from serde to cover it, but then it turned out csv crate does not support deserialization for them. So I had two options there: write some in between struct for parsing or implement custom deserialization for my enum instead of using `derive`. I've decided for using the first one, for easier review, but I in the production like code I would be leaning more into custom deserialization sotluion.

### HashMaps

I'm totally aware of poor performance of the HashMap on u16, and limiting ourselves to single thread (unless replacing with `DashMap` or wrapping in some RwLocks/Mutexes), but I found out that this is enough for this assesment. We could consider some non hashing hashers there or some more performant like phf in case it would become bottleneck in the future.

### Primitives usage

Normally for money transactions we would probably be using something like <https://crates.io/crates/rust_decimal> for improved correctness, but for the sake of this assesment and guarantees of the precision, I've decided to not complicate it.

## AI usage

I've not used any AI to generate anything there, but I think that covering more example files in `tests/test_cases` would be very good place to use it.
