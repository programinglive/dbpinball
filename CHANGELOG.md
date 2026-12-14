# Changelog

All notable changes to this project will be documented in this file. See [standard-version](https://github.com/conventional-changelog/standard-version) for commit guidelines.

### [0.1.9](https://github.com/programinglive/dbpinball/compare/v0.1.8...v0.1.9) (2026-12-14)


### 📝 Documentation

* **website:** add Changelog page and navigation link ([#52](https://github.com/programinglive/dbpinball/issues/52)) ([ecdc0db](https://github.com/programinglive/dbpinball/commit/ecdc0db4b126cac90df68037feeac102a0590dec))
* **website:** document Full Copy, SSH tunnel flags, and in-app updater ([#51](https://github.com/programinglive/dbpinball/issues/51)) ([85b5135](https://github.com/programinglive/dbpinball/commit/85b51353619bbb9717387c3679cb38332a576ba7))


### 🧹 Chores

* **ci:** repair the baseline (tauri pin, license bundle, adapter deps, rust advisories) ([84562e2](https://github.com/programinglive/dbpinball/commit/84562e2871fd684e42f05d8a031be8aa4efebf82))
* **deps:** bump @commitlint/cli from 20.1.0 to 21.3.0 ([a42e5ea](https://github.com/programinglive/dbpinball/commit/a42e5ea24a1358549cca05cfe4859dbd29b498ea))
* **deps:** bump @commitlint/config-conventional from 20.0.0 to 21.2.4 ([d5e02c9](https://github.com/programinglive/dbpinball/commit/d5e02c9160fd11474cd900680d6413185324ab33))
* **deps:** bump @vitejs/plugin-react from 4.7.0 to 6.3.1 ([2d80a58](https://github.com/programinglive/dbpinball/commit/2d80a58bc8a853ce0319f819f273027ec1bd9ce3))
* **deps:** bump cookie from 0.18.2 to 0.18.3 ([2afd2e4](https://github.com/programinglive/dbpinball/commit/2afd2e464ae43e7ce268e555a09e6e2679d90547))
* **deps:** bump dirs from 5.0.1 to 7.0.0 ([#54](https://github.com/programinglive/dbpinball/issues/54)) ([813e222](https://github.com/programinglive/dbpinball/commit/813e222bc83b3f6913defbee3868a503089ad5a6))
* **deps:** bump keyring from 2.3.3 to 4.2.0 ([39f0441](https://github.com/programinglive/dbpinball/commit/39f0441ac7590e596c880bd4e9f8366aeb74a440))
* **deps:** bump the npm-minor group across 1 directory with 24 updates ([e2e7a16](https://github.com/programinglive/dbpinball/commit/e2e7a16648e5bfa0a5e8efeea182e5dd61fd7c1f))
* **deps:** bump the rust-minor group across 1 directory with 8 updates ([a40e0db](https://github.com/programinglive/dbpinball/commit/a40e0db62c9b680c7d1d25a8d2ea6bc612721c09))
* **deps:** bump typescript from 5.8.3 to 7.0.2 ([9954ef5](https://github.com/programinglive/dbpinball/commit/9954ef547d71d9c648f1082ef07181961dbee71b))
* **deps:** drop the removed baseUrl option for TypeScript 7 ([b180d4c](https://github.com/programinglive/dbpinball/commit/b180d4cea6dcabacc4ed5b55b38d1f33b256fcab))
* **deps:** lock the native platform packages for linux CI ([ea5fce9](https://github.com/programinglive/dbpinball/commit/ea5fce971282f85255e2fc1e925ba948d8c1f448))
* **deps:** lock the TypeScript 7 native platform packages ([4f6c464](https://github.com/programinglive/dbpinball/commit/4f6c46437f739f18c299b7d9c036161d196083b5))
* **deps:** merge main into the keyring 4 branch ([9ad6610](https://github.com/programinglive/dbpinball/commit/9ad661062f52e8377ad4eb93d09c0e380d1b775b))
* **deps:** merge main into the TypeScript 7 branch ([599a4d9](https://github.com/programinglive/dbpinball/commit/599a4d977fb8498e964309ebf9deb333e3b79c2b))
* **deps:** migrate the keyring credential calls to the v4 API ([4274e0b](https://github.com/programinglive/dbpinball/commit/4274e0ba7ac0bb73cc6ee7e138f46a8a83b8cc16))
* **deps:** pair plugin-react 6 with vite 8 and relax npm peer resolution ([bcd72e9](https://github.com/programinglive/dbpinball/commit/bcd72e998781ada006ce086be5564f5a3950ee5a))
* **deps:** tilde-pin the tauri npm packages to the rust crate minor ([5f984ae](https://github.com/programinglive/dbpinball/commit/5f984ae08c85331acb48e7fa53e32c1952bff80c))
* pin the transitive commitlint filter dep for the npm ci sync check ([6a8700f](https://github.com/programinglive/dbpinball/commit/6a8700f98155dee86210d4f3eb3d168889a64ba1))
* regenerate the license bundle for the keyring 4 branch ([eeaf5a8](https://github.com/programinglive/dbpinball/commit/eeaf5a8d4a6cefd51880b0606e47211aa3f8e638))
* regenerate the lockfile from scratch with npm 10 ([ca82e09](https://github.com/programinglive/dbpinball/commit/ca82e0911ac4964c03446e2dd0378aa208ed9bc7))
* regenerate the lockfile without stale node_modules so platform optional deps survive ([abfefd7](https://github.com/programinglive/dbpinball/commit/abfefd7e686c0aabd2e32211fb4c4f003e2cb4e0))
* resync the lockfile with npm 10 and refresh the license bundle ([0f30904](https://github.com/programinglive/dbpinball/commit/0f30904ba9b9a9bd856d34978e1e806991ffa104))


### ✨ Features

* **engine:** add SQLite query runner with pooled connection reuse ([#67](https://github.com/programinglive/dbpinball/issues/67)) ([bce8d37](https://github.com/programinglive/dbpinball/commit/bce8d37da4a050ba8915e4c1e49116597be91c14))

### [0.1.6](https://github.com/programinglive/dbpinball/compare/v0.1.5...v0.1.6) (2025-11-14)


### 🧹 Chores

* refine workspace topbar and collapse empty functions section ([bfe8ceb](https://github.com/programinglive/dbpinball/commit/bfe8cebd29ba3af64994d8805e2c89ae3ecdceea))
* simplify items workspace to pure table view ([1f51c32](https://github.com/programinglive/dbpinball/commit/1f51c3256f8b455bfaa3562f07f2e6eee6f1d28d))


### ♻️ Refactors

* connections page and polish workspace UI ([86008b9](https://github.com/programinglive/dbpinball/commit/86008b920182d833a0f273eb1701101556873528))


### ✨ Features

* add dual column resizing for result grid ([a64e2c3](https://github.com/programinglive/dbpinball/commit/a64e2c344c79373808691cc460f373b14295b99b))
* compact centered connection dialog and bump sqlx 0.8 ([413be20](https://github.com/programinglive/dbpinball/commit/413be207e6ba2994dc79b2e16611aedce400f1de))
* lock workspace layout and add ResultGrid tests ([e13a75b](https://github.com/programinglive/dbpinball/commit/e13a75b4bf57a33272cc081026a6d53c01251dbd))
* **result-grid:** add helper horizontal scrollbar with tests and docs ([2bd583d](https://github.com/programinglive/dbpinball/commit/2bd583d525a72163d211ca5fd185b3d02c4e8b0b))
* **workspace:** add ctrl+w tab close shortcut with tests and docs ([8d94ea4](https://github.com/programinglive/dbpinball/commit/8d94ea41facda72700ca5c2b83656aa842659c16))


### 📝 Documentation

* **release-notes:** add explicit 0.1.3-0.1.5 sections ([a800fce](https://github.com/programinglive/dbpinball/commit/a800fce215418c581f7215d99faf0c0d20cac05a))

### [0.1.5](https://github.com/programinglive/dbpinball/compare/v0.1.4...v0.1.5) (2025-11-14)


### ✨ Features

* add database button to workspace topbar ([137a72a](https://github.com/programinglive/dbpinball/commit/137a72ad96fee766682f93a02ab66b91527a9ee3))
* add TablePlus-style tab bar to workspace panel ([a3e3991](https://github.com/programinglive/dbpinball/commit/a3e3991bee1f2c2f4bf6f288c41b5e195298c3d6))
* refine items sidebar and database picker ([b406490](https://github.com/programinglive/dbpinball/commit/b406490388c28af446843fc3001775d7d423967e))
* refine TablePlus toolbar styling ([86d3555](https://github.com/programinglive/dbpinball/commit/86d3555d26cdcad3ae1c79178f13d6be5fc45309))

### [0.1.4](https://github.com/programinglive/dbpinball/compare/v0.1.3...v0.1.4) (2025-11-13)


### 🐛 Bug Fixes

* improve connections workspace responsive layout ([467ab0c](https://github.com/programinglive/dbpinball/commit/467ab0c21feb6e8c9a6c7bb6d3a4a80479ee08a3))


### ✨ Features

* auto-fullscreen workspace overlay ([e46c35f](https://github.com/programinglive/dbpinball/commit/e46c35f8cde3f6b25d81f5b6ea1e8d236614b230))
* **tauri:** add postgres table list and query support ([6f49d12](https://github.com/programinglive/dbpinball/commit/6f49d12bd9dc43fb5a1e81bee92639c83ce89b9e))


### ♻️ Refactors

* connection picker styling and layout refinements ([33357a6](https://github.com/programinglive/dbpinball/commit/33357a69cc14e1f0672d0c3ada366b278a479ac9))
* streamline workspace top bar UI ([285b852](https://github.com/programinglive/dbpinball/commit/285b8528d7b2f57073520e701855f72ddda986a3))

### [0.1.3](https://github.com/programinglive/dbpinball/compare/v0.1.2...v0.1.3) (2025-11-11)


### ✅ Tests

* cover connections context menu and failure flows ([a584747](https://github.com/programinglive/dbpinball/commit/a584747b24121fed33fc83e94ecc63d546f2ebfc))

### [0.1.2](https://github.com/programinglive/dbpinball/compare/v0.1.1...v0.1.2) (2025-11-11)


### 📝 Documentation

* relocate release notes under docs directory ([618a05d](https://github.com/programinglive/dbpinball/commit/618a05d0249a6e69ebb6659212be898f8f61c97a))


### ♻️ Refactors

* simplify app layout to connections-only with toolbar dropdown ([102d3a4](https://github.com/programinglive/dbpinball/commit/102d3a4d0a4e40d0e463321a141e007db1d355d7))


### ✨ Features

* add list_databases command for MySQL and PostgreSQL ([974afd1](https://github.com/programinglive/dbpinball/commit/974afd1fa09cad199bdee30bd49e79273318774e))
* implement workspace overlay with TablePlus-style layout ([69259cf](https://github.com/programinglive/dbpinball/commit/69259cf2255c6b3bb3504db9e3ee855a923191a6))


### 🧹 Chores

* add context-menu UI component ([cb20dd0](https://github.com/programinglive/dbpinball/commit/cb20dd00746c738bf7c2c43e6d4c1c17825483e4))
* update dependencies and minor component fixes ([c8de68c](https://github.com/programinglive/dbpinball/commit/c8de68c824ca00832231de528c8cf0eb06a80b59))

### 0.1.1 (2025-11-11)


### ✨ Features

* initial dbpinball project setup with tauri, react, and database operations ([27f5243](https://github.com/programinglive/dbpinball/commit/27f5243e464cc484fa12304ee46990275abfa55a))


### 🐛 Bug Fixes

* update tailwind v4 css syntax, add build scripts, and fix dead code warning ([9f1db6a](https://github.com/programinglive/dbpinball/commit/9f1db6a7d1876893932975e6e9495e947e76aea8))


### 📝 Documentation

* add comprehensive commiter setup and usage guide ([302e9d6](https://github.com/programinglive/dbpinball/commit/302e9d650c6b827c1f0f03719a91a591bb875e45))
* add github setup and commiter integration summary ([e334191](https://github.com/programinglive/dbpinball/commit/e33419197bf61c79fb497abec95578960222eef2))
* add prd and release notes; fix tailwind and config warnings ([269bf9a](https://github.com/programinglive/dbpinball/commit/269bf9a2754de230d996fa95e11b27b9d4546cc6))
* add quick commands reference guide ([7efd8e4](https://github.com/programinglive/dbpinball/commit/7efd8e4c3a3c57f1646128cb486a2bac9bf65822))


### 🏗️ Build System

* align release script imports with commiter package ([95833f4](https://github.com/programinglive/dbpinball/commit/95833f4bec45d30ff802afb5e9add2a783d2bc95))
* convert release script to cjs for node esm support ([d6d5c0a](https://github.com/programinglive/dbpinball/commit/d6d5c0a31a3d51024c0037d9d3a0ee1b438f7e7f))


### 🧹 Chores

* remove legacy release script ([741d731](https://github.com/programinglive/dbpinball/commit/741d7316ae12d4c023019be1070bdfe4a31e612c))
