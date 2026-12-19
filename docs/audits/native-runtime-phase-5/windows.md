# Windows compatibility

The [untouched Phase IV control](https://github.com/kujolang/kujo/actions/runs/50502189400/job/155827771501)
ran at 707c1d14 on Windows x64. It reproduced 1,437 passes, eight failures and
nine existing ignores. The [first candidate](https://github.com/kujolang/kujo/actions/runs/50502831504/job/155829755791)
at 88939ac7 passed all eight alongside the new cases, 1,449 library passes,
nine ignores, and 32 native-default integration passes. The protected
descriptor checks and synchronized stress cases were expanded in 5e282166.

| Original failure | Cause | Change and verification on Windows x64 |
|---|---|---|
| Docgen cache replacement | An open reader prevented replacing the old name | Runtime fix. Publish a complete sibling with handle-relative replacement. The existing reader retains the old bytes and a fresh reader sees the new bytes. |
| Routed upload overflow and unsafe directory | The test expected a Unix spool on a platform where the policy rejects spooling before reading | Platform contract. Exercise policy rejection with declared sizes, check cursor position and verify cleanup. Retain the overflow and unsafe-directory cases on Unix. |
| Routed upload streaming | The test required a successful Unix spool on Windows | Platform contract. Assert the documented denial without consuming the stream or creating residue. Keep exact streaming and hash assertions on Unix. Windows disk spooling remains unsupported. |
| Concurrent AI cassette publication | Readers and competing replacement operations could cause publication to fail | Runtime fix. Use independently created private siblings and publish the completed file relative to the pinned directory. Test concurrent whole records, privacy, redaction and cleanup. |
| TLS handshake timeouts | A duplicate socket handle did not reliably reflect the temporary setting | Portable test fix. Inspect the socket used by the handshake and verify restoration. |
| SQLite pool capacity | A Rust thread name containing double colons produced an invalid Windows filename | Portable test fix. Use an isolated temporary database, assert timeout and connection-error counts and verify slot reuse. |
| Installer catalog | Splitting a shell here-document on literal LF delimiters rejected CRLF checkouts | Portable test fix. Parse complete logical lines and reject malformed rows and missing terminators. Exercise both newline formats. |
| HTTP serving root | EOF left the response file and root handles open during cleanup | Portable test fix. Drop both after the body assertions, then require successful removal. |

Publication guarantees whole-file visibility on a supported filesystem. It
does not promise persistence after power loss. The NT implementation uses
a protected owner-rights ACL, checks descriptor lengths, and fails closed
when the filesystem cannot provide the required semantics. It never
deletes a destination to work around a sharing error. The new FFI is
confined to the Windows file module. Inventory totals change from 275 to
279. Ordinary confined writes retain their distinct replacement policy.

The [integrated Windows job](https://github.com/kujolang/kujo/actions/runs/50507527180/job/155844296182)
passed 1,455 library tests with nine existing ignores, including all eight
original names and the new synchronized ACL stress test. The two parity
steps reported 1,585 aggregate passes including overlapping cases. Other
targets passed their Unix streaming and permission assertions. No new
ignore, platform-wide exclusion or blanket status-code allowance was used.
