# Changelog

## [4.0.0] - 2026-12-23

[Compare ae0cf59 ... 2afc1ea](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/ae0cf59d608a2fc03736b69750caee4be2c00aed...2afc1ea1f4e616104ee78a95b595106480c2cf36)

### Miscellaneous Tasks



- Upgrade mapreduce-plonky2 to v4.0.0 - in [PR #247](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/247)

## [3.0.0] - 2026-12-23

[Compare dbebb26 ... ae0cf59](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/dbebb26ee42f707536d2312f559f8959fbb2a080...ae0cf59d608a2fc03736b69750caee4be2c00aed)

### Features



- Add BLS12-381 for Groth16 - in [PR #241](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/241)


### Refactor



- Mmap query and preprocessing PPs - in [PR #237](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/237)


### Miscellaneous Tasks

- *(docker)* Fix worker docker build - in [PR #242](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/242)



- Update devenv ([a074c73](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/a074c73b0a357edcfbf36461b8d3acbe1c20790e))

- Move to the ephemeral ARC runners ([112b360](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/112b360b3a48176999e31171b1158e6bc948255f))

- Fix worker docker build - in [PR #242](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/242)

- Upgrade gnark - in [PR #243](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/243)

- Alternative curve for PPs generation - in [PR #244](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/244)

- Align lgn-auth version - in [PR #245](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/245)


### Release



- V3.0.0 - in [PR #246](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/246)

## [2.0.1] - 2025-07-17

[Compare 12a6201 ... dbebb26](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/12a6201df12a77542b99474e0ed8cb4fc32ea4e6...dbebb26ee42f707536d2312f559f8959fbb2a080)

### Features



- Add a tracing option to `one-shot` to dump PIs - in [PR #232](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/232)


### Bug Fixes



- Ensure tmp input files are persisted - in [PR #234](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/234)


### Documentation



- Add versioning strategy section to README - in [PR #229](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/229)


### Miscellaneous Tasks



- Log promethesu port if initialisation fails - in [PR #233](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/233)

- Update protobuf - in [PR #236](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/236)


### Buil



- Set ulimit before running a worker - in [PR #231](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/231)

## [2.0.0] - 2025-06-06

[Compare 0911344 ... 12a6201](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/0911344d37887efecb315bfec17558ca2653defb...12a6201df12a77542b99474e0ed8cb4fc32ea4e6)

### Bug Fixes

- *(auth)* Read signatures both in hex and json formats - in [PR #228](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/228)



- Read signatures both in hex and json formats - in [PR #228](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/228)


### Miscellaneous Tasks



- Make the default worker large - in [PR #227](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/227)


### Build



- Prepare release/v2.0.0 - in [PR #230](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/230)

## [1.1.10] - 2025-05-27

[Compare 621eccd ... 0911344](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/621eccd4e0ba35a8b93286ba6a8f2e02f706f263...0911344d37887efecb315bfec17558ca2653defb)

### Features



- Resumable PPs download - in [PR #185](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/185)

- Add a way to override the automatically detected PPs version - in [PR #187](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/187)

- Write exit reason - in [PR #192](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/192)

- Upgrade mp2 - in [PR #184](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/184)

- Add offchain extraction - in [PR #195](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/195)

- Implement operator de-registration - in [PR #194](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/194)

- Migrate from ethers to latest alloy - in [PR #210](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/210)

- Incremental offchain hashing - in [PR #218](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/218)


### Bug Fixes



- Cap scapegoat tree depth - in [PR #172](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/172)

- Handle panic / errors - in [PR #183](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/183)

- Devenv syntax issue - in [PR #189](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/189)

- Change version requirement from `^M.m.p` to `^M` - in [PR #199](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/199)

- Fix serde - in [PR #201](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/201)

- Remove useless clippy warning in Docker workflow - in [PR #162](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/162)

- Correct prometheus partition names - in [PR #206](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/206)

- Revert "correct prometheus partition names" - in [PR #207](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/207)

- Initialize metrics with correct task types - in [PR #208](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/208)

- Provide the previous revision - in [PR #211](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/211)

- Also provide previous epoch in IVC - in [PR #212](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/212)

- Update devenv - in [PR #220](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/220)


### Refactor



- Simplify traits - in [PR #176](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/176)

- Remove generic message type - in [PR #179](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/179)


### Documentation



- Add configuration details - in [PR #188](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/188)


### Performance



- Remove cloning - in [PR #178](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/178)


### Miscellaneous Tasks

- *(ci)* Adds a cargo build to the docker ci run - in [PR #209](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/209)



- Remove experimental - in [PR #173](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/173)

- Cleanup dead code - in [PR #175](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/175)

- Dont bail on error - in [PR #181](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/181)

- Upgrade deps - in [PR #182](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/182)

- Simplify logs and metrics - in [PR #190](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/190)

- Update deps - in [PR #197](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/197)

- Add block_nr and is_first_block flags - in [PR #200](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/200)

- Move PPs generation to worker - in [PR #204](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/204)

- Fix PPs workflow - in [PR #205](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/205)

- Update dependencies - in [PR #203](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/203)

- Adds a cargo build to the docker ci run - in [PR #209](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/209)

- Removed unused dep - in [PR #217](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/217)

- Reapply PR #210 - in [PR #214](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/214)

- Pin rust - in [PR #219](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/219)

- Update default PPs URL - in [PR #222](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/222)

- Fix PPs generation - in [PR #221](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/221)


### Build



- Follow MR2@main - in [PR #177](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/177)

- Simplify worker configuration in devenv ([887e4a5](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/887e4a55189663011de5244744cb1edcaa447d35))

## [1.1.8] - 2025-03-24

[Compare 0edb57f ... 621eccd](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/0edb57f3b8f596f863281e96a3f6969b3a8bb2c7...621eccd4e0ba35a8b93286ba6a8f2e02f706f263)

### Features



- Add readiness check server using warp - in [PR #159](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/159)

- Add liveness check for lgn coprocessor - in [PR #161](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/161)

- Skip PP download when using dummy prover - in [PR #156](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/156)


### Bug Fixes



- Download must be inside a blocking context - in [PR #166](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/166)


### Miscellaneous Tasks



- Update MR2 - in [PR #168](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/168)


### Build



- Prepare v.1.1.8 release - in [PR #171](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/171)

## [1.1.6] - 2025-02-25

[Compare d06b037 ... 0edb57f](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/d06b037a859168a467b5d87654fadce4af0dc96e...0edb57f3b8f596f863281e96a3f6969b3a8bb2c7)

### Features



- Integrate mp2 batch queries feature - in [PR #129](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/129)

- Panic! on error - in [PR #158](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/158)


### Bug Fixes



- Add mp2 version as a path to the download params URL - in [PR #140](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/140)

- Fix config deserializing - in [PR #154](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/154)

- Do not exit when task deserialization failed - in [PR #155](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/155)

- Groth16 prover fails to initialize - in [PR #157](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/157)


### Refactor



- Convert to the new gRPC gateway - in [PR #142](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/142)


### Miscellaneous Tasks



- Add a PR linting step - in [PR #141](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/141)

- Add Release workflow - in [PR #143](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/143)

- Update prepare-release.yaml, change org name to lowercase - in [PR #145](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/145)

- Update permissions in prepare-release.yaml - in [PR #148](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/148)

- Rustfmt changes - in [PR #153](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/153)

- Update dependencies ([42b990b](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/42b990bf4c6079d2d8d92c49e09cf4248c67fba9))

- Update dependencies ([e1634be](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/e1634be4329676b6d36b7533b897569f6875fbb2))

- Update package versions to 1.1.6 - in [PR #160](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/160)

## [1.1.2] - 2024-12-10

[Compare c001813 ... d06b037](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/c001813c06a69946ea29d13cb91b0b1c8e510c47...d06b037a859168a467b5d87654fadce4af0dc96e)

### Features

- *(worker)* Adds grpc protocol to gateway connections - in [PR #95](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/95)



- Update MR2 - in [PR #94](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/94)

- Adds grpc protocol to gateway connections - in [PR #95](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/95)

- Show failing task ([9fb09c0](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/9fb09c064f056b84b7e298c7bdbd53b2ea8efe05))

- Implement tabular queries - in [PR #114](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/114)


### Bug Fixes



- Forward proving errors & panics to the GW - in [PR #99](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/99)

- Try to stringify worker panic ([be6a8a9](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/be6a8a9bb4ee66930fb55f412321841bfb30d5b7))

- Show worker backtrace on panic ([4e72ece](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/4e72ecedad89415794003d4281de33a9875d9219))

- Update one-shot ([a595e64](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/a595e64f784062f963880ad7ed030f508fb1efcc))

- Always check checksums at worker startup - in [PR #102](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/102)

- Update dummy prover ([281f545](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/281f545c49404bf2c66e50a05e87cfd3e2df507b))


### Refactor



- Only use combined routing key - in [PR #84](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/84)

- Unify error and panic processing for ws ang grpc - in [PR #101](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/101)

- Homogeneize worker logging - in [PR #120](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/120)


### Testing



- Run locally - in [PR #86](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/86)


### Miscellaneous Tasks



- Update mr2 - in [PR #79](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/79)

- Update MR2 ([f943e6e](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/f943e6ee3d2209384b92673eb064997a3379f5bf))

- Update mr2 ([9d0ca30](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/9d0ca3014b177ec9891120a74214dcda162eeb79))

- Update mr2 - in [PR #85](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/85)

- Sync snake oil keys ([4f999c5](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/4f999c5a1836192e7082f166e0305545a9dd0f77))

- Fix-pipeline - in [PR #100](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/100)

- Bumps object_store version - in [PR #111](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/111)


### Build



- Add the `worker-lgn` and `worker-lgn-dummy` aliases - in [PR #106](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/106)

## [1.0.1] - 2024-09-07

[Compare 56debff ... 5191982](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/56debff8d3f159cb738a503eea08d27a78becf95...51919828e2d1a8e92bc842ac8819080512caea8f)

### Bug Fixes



- Run tests in CI - in [PR #67](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/67)


### Refactor



- Compute cryptographic IDs in the QE - in [PR #66](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/66)

## [1.0.0] - 2024-09-03

[Compare e5144f1 ... 56debff](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/e5144f13bedf03ffc2b8fb3a92cf48feac8affac...56debff8d3f159cb738a503eea08d27a78becf95)

### Miscellaneous Tasks



- Update dependencies ([5917f9b](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/5917f9bad3bc76e24c4e28f7e1b0da107341994e))

- Pin mr2 ([06d6410](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/06d6410143d7a9c4d95e2be9ba8d6a2cc18f6170))

- Dependencies ([ab8ca90](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/ab8ca9005e22693321ee04877574e5d0f6851691))


### Buid



- Pin mr2 on main ([e93d302](https://github.com/Lagrange-Labs/lgn-coprocessor/commit/e93d3024c3a3574f539bf2a1c778f11b8ef4511a))

## [1.0.0rc1] - 2024-09-02

[Compare 3820423 ... e5144f1](https://github.com/Lagrange-Labs/lgn-coprocessor/compare/38204236379c8c86f5f7f61af0f8491b8881a9f4...e5144f13bedf03ffc2b8fb3a92cf48feac8affac)

### WIP



- V1 - in [PR #44](https://github.com/Lagrange-Labs/lgn-coprocessor/pull/44)

## [0.2.0] - 2024-06-01
<!-- generated by git-cliff -->
