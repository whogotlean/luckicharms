# Lucki Charms 0.1.0-beta.3

Modified by [whogotlean](https://github.com/whogotlean) on 2026-12-30.

- Set fresh profiles to Series X by default. Use fixed output dimensions and 60 FPS targets for both comparison profiles.
- Separate comparison data, record applied graphics fields and report RT bindings after world entry.
- Remove iteration caps from normal shader translation. Unbounded loops need driver validation before general use.
- Reuse pipeline handles, reduce descriptor storage and recognize additional proven shader loops.
- Include optional RT size caching inspired by [Tequila](https://github.com/recompdev/tequila/commit/6c821b9a6). It stays off in the default and comparison launches.
- Keep the AMD driver safeguards. See NATIVE-REVIEW.md for outstanding limitations.

# Lucki Charms 0.1.0-beta.2

- Read the exact D3D12 indirect argument size for each command. Require the full record to be backed before recording GPU work or diagnostic copies.
- Count direct and indirect mesh calls, missing mesh mappings and null pipeline inputs. Log the active pipeline wait and glass exclusions.
- Add optional Series S and X comparison launches, with shader path overrides cleared in the child process. Regular launches retain their graphics menu.
- Keep the existing driver safeguards and loop limits. No frame-rate or visual parity claim.

# Lucki Charms 0.1.0-beta.1

Modified by [whogotlean](https://github.com/whogotlean) on 2026-12-28. The source snapshot is based on Suspect Native 3.0.1 by the Suspect project (DKSus17), archive SHA-256 63CB904C88B4228A7574A44E18CB71EC4683898CB1DB27837CB590CD6EB9F28D.

## Development history

whogotlean carried the following changes forward from their own earlier builds of Ember and Lucki Charms.

- Ember 14f5bc5e and LarpCity 1304d86 informed the bounded pipeline writer queue increase from 256 to 1,024 entries.
- Ember 7d5cf334, LarpCity 3e60247 and vodka-rdna 598d6ba3 informed the FSR frame timing and motion scale checks. This adapts only the input checks.
- Earlier Lucki Charms work on the VDL-FSR base (a67ce90) informed upload preparation. Thanks to VDL-FSR and vodka-rdna contributors.

## Upstream and artwork

- Suspect Native, based on Darner v2026.12.25.01 by TrustNo1 and contributors. Native Windows work derives from Hustler by CoinTosser. The original worldsmith trainer attribution remains in the upstream notices. See CREDITS.md and NOTICE.md for the complete inherited contributor and project lists.
- The cereal-box image was supplied by the project owner. Original image creator unknown. No endorsement implied.

## Changes in this fork

The native renderer copies texture payloads before acquiring the pending queue lock. It primes up to two upload chunks if enough memory remains and trims unused texture cache space gradually. Set LUCKI_UPLOAD_PRIME=0 and LUCKI_CACHE_MARGIN_MB=0 to disable those two policies. The defaults enable conditional priming and a 2,048 MiB margin. These switches do not revert the other changes.

The public build locks the stock trainer, omits its action callback and keeps a separate input-only path for normal game controls. The inherited source contains upstream trainer definitions. The release contains no private trainer or personal play profile. Launcher branding, icon, window titles, UI labels, default storage and packaging differ from Suspect. The original upstream README is retained as UPSTREAM-README.md. Its build and release instructions describe the upstream project.

The Windows package includes the Microsoft D3D12Core runtime and license. Other dependencies retain their notices. The corresponding source is the GitHub tag matching this release. This beta is provided without warranty.

The upstream bench-kit save was removed. The launcher declines to write benchmark data and tests use a synthetic three-byte fixture.
