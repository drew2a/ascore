# What maintainers name when they clean up structure

## Sample and method

134 pull requests read (title and body; long bodies cut at about 1100 characters), out of 135 drawn. They come from the register in `notes/calibration`: cycle-removal and "more modular" lists (TypeScript, Python, Rust, Go), the similar-tools lists, file splits, Go module-split and wrapper lists, and the known clean-ups. Linked tracking issues were read where one stated a motive; they enrich quotes but add no pull request to the counts.

A pull request may carry several themes, so counts do not add up to 134. Coding was done by one reader, by hand, without a second check.

Three cautions before reading the counts:

- **The sample was chosen by title and set.** Cycle lists dominate, so cycles dominate. The counts describe this register, not maintainers at large.
- **Many bodies are written by coding agents** (several say so: Jules, Claude, Codex, Devin). They are not all a practitioner's own words.
- **In Go an import cycle does not compile**, so "avoid an import cycle" there often means "the build would refuse this".

## Themes

Columns: number of pull requests naming the theme; whether a graph of imports between files could see it in principle.

| Theme | PRs | Graph sees it? | Quotes |
|---|---|---|---|
| Cycle removed, no consequence stated | 63 | Yes. A cycle is a property of the graph. | "the circular imports that have been plaguing us" (PrefectHQ/prefect #17003). "Currently mypy has a 47 module import cycle, which is not great." (python/mypy #7397) |
| Layering, who may import whom, ownership of code by a module | 18 | Partly. Edges are visible; the allowed direction is not written in them. | "anything else which depended on `state/backups` now depended on state" (juju/juju #1202). "leaving all other layers unguarded" (ChisaAlter/Wisle #796) |
| File or module too large or mixed | 18 | No. Length and mixed subject are inside a file; fan-in and fan-out only hint. | "Things were already getting a bit unwieldy" (getsentry/sentry-python #952). "all crammed into one file" (jasonkneen/tiny-world-builder #20) |
| Consumers pull in dependencies they do not need | 15 | Partly. Needs outside libraries and package boundaries in the graph. | "Consumers of e2e-framework currently pull in testify transitively for no reason." (kubernetes-sigs/e2e-framework #546). "reducing the overall dependencies for the project" (open-telemetry/opentelemetry-go #985) |
| A rule in CI or lint that keeps the structure (a remedy more than a motive) | 13 | Partly. It can check cycles; other rules must be told to it. | "so circular module dependencies are caught in CI" (xtermjs/xterm.js #5969) |
| Cycle that breaks something: crash, failed import, failed build or CI | 12 | Partly. It sees the cycle, not whether load order will trigger it. | "every job in it vanished from the Dagster UI and its schedules stopped firing" (PostHog/posthog #73327). "`enqueue is not a function` failures" (tryethernal/ethernal #1271) |
| Extract for reuse by other packages or callers | 11 | Partly. It sees who imports what, not who would like to. | "use the config on all backend packages ... without creating a circular dependency with `cli`" (n8n-io/n8n #9325). "This prevented other generic APIs (like Tooling API) from leveraging the unified stream implementation" (madmax983/force-rs #439) |
| Readability, maintenance, "better place" | 8 | No. It is a judgement about people reading code. | "for easier maintenance" (appy-one/acebase #265). "moved some functions around to better, more logic places" (getsentry/sentry #90273) |
| Duplicated code or definitions | 7 | No. Copies need not import each other. | "the permission list was written out in 5 places" (kubb-labs/kubb #4777). "Shared input rules and tool names were translated repeatedly" (leaperone/vibeface #837) |
| Hide or swap a library or backend behind own interface; narrow a public surface | 5 | Partly. It sees direct imports, not types leaking through signatures. | "alternative backends (DynamoDB, MySQL, etc.) can implement the same interfaces" (zeevdr/decree #3). "no `echo.*` symbol appears in code an application developer writes" (gaborage/go-bricks #627) |
| Build, type-check or tool speed; run speed | 4 | Partly. Cycles and fan-out bear on it; the timing is not in the graph. | "The compiler is now _10-25% faster_" (microsoft/TypeScript #51387). "extraordinary long times it takes to run `pytype`" (pytest-dev/pyfakefs #787) |
| Startup time and lazy loading | 4 | Partly. It needs to tell static from lazy imports and to know entry points. | "children don't drag in litellm / llama_index / numpy" (Kiln-AI/Kiln #1696) |
| Bundle, binary or package size | 4 | Partly. Reachability is visible; bytes and tree-shaking are not. | "it bundles almost everything inside (components, woff2 fonts, react, etc.)" (excalidraw/excalidraw #9285) |
| Testability | 3 | Partly. It shows what a test must load, not whether it can be faked. | "Implementing `new` classes for unit testing is difficult because of the circular dependencies." (KittyCAD/modeling-app #8440) |
| Unblock a planned change | 3 | No. The plan is not in the code. | "unblock us from converting the plugins to ESM" (RaspberryPiFoundation/blockly #10612) |
| Help type checkers and the team's own tooling | 2 | Partly. It sees the cycle, not how a tool walks it. | "can prevent the django-stubs mypy plugin from inferring types" (zulip/zulip #23040) |
| No motive and no theme | 10 | | Title or template only. |

Any cycle theme (the two cycle rows together): 75 of 134.

## From linked tracking issues (not counted)

The issues state the costs far more fully than the pull requests do.

- "Circular dependencies negatively impact our tooling and developer feedback loops." (grafana/grafana issue #117123, which also names unit test startup, test isolation and watch mode)
- "a significant impediment to performance, developer velocity, and maintainability" (MetaMask/metamask-extension issue #29736, which also lists bundle size, hot reloading and onboarding)
- "Example of change introducing the harmful pattern but passing CI" (xtermjs/xterm.js issue #5897)
- "any package that depends on `pkg/cli` creates an import cycle" (helm/helm issue #31965)

## Motives an import graph cannot see at all

- A file that is long or holds several subjects.
- Duplicated code, constants or definitions.
- Readability, maintenance, "a more logical place", onboarding.
- A planned change the clean-up prepares (a new module system, a feature, a release).
- Behaviour at run time: how much faster, how many bytes smaller, whether a load order will in fact crash.
- Intent: which direction a dependency is allowed to have, and who owns a piece of state.

The last two are limits of the graph alone. The graph shows the edges involved, but not the fact the maintainer cares about.

## Pull requests read

aimpact-inc/repo-harness #3521 #3621; anza-xyz/kit #1469; appy-one/acebase #265; astropy/astropy #20485; atomantic/PortOS #18039; availproject/op-evm #33; avgas-web/TQ #122; aws/aws-advanced-go-wrapper #94; caozhiyuan/copilot-api #599; Chaim12345/webprobe #430; ChisaAlter/Wisle #791 #796; claquesous/radio-stream-manager #1; codaxy/cxjs #1387; CodeCrazeCodeCrazeDev/tradingbot #32; cornerstonejs/cornerstone3D #1433; Curbob/LobsterBoard #22; curvefi/curve-frontend #3736; cyrinux/ichor #786; D0ubleD0uble/rust-j2k #696; damacus/unifi-release-announcer #159; damien-robotsix/robotsix-modules #256; dask/dask #11472; dataform-co/dataform #1918; datahub-project/datahub #6719; datamodel-code-generator/datamodel-code-generator #7310; debayansamal/port-mortem-picomatch-go #8; deepset-ai/haystack #59; docker/cli #6239; dynamite-systems/napoln #135; excalidraw/excalidraw #9285; flageval-baai/FlagEval #5; flant/shell-operator #828; gaborage/go-bricks #627; gchq/Bailo #4507; GeneGulanesJr/LaPis #155; getsentry/sentry #90273; getsentry/sentry-python #952; giahao1609/my-agent #15; go-steer/core-agent #1697; googleapis/google-cloud-python #269; gorse-io/goat #51; Grzybol/MinecraftAIChatService #3; gvallee/go_util #3; hashicorp/boundary #1346; hashicorp/nomad-pack #157; helm/helm #31970; HiveForensics-AI/knolo-core #235; home-assistant/core #111875; homeassistant-ai/ha-mcp #2625; huynth1801/myshop-astro #35; jasonkneen/tiny-world-builder #20; JimmyMederos/grapt #174 #115; juju/juju #1202; kaitranntt/ccs #1843; Kiln-AI/Kiln #1696; kitsuyui/sxd_html #109; KittyCAD/modeling-app #8440; kubb-labs/kubb #4777; kubernetes-sigs/e2e-framework #546; kubernetes-sigs/kustomize #3427; kubestellar/console #24397 #25191; kubevirt/kubevirt #12937; Kuper-Tech/work #5; kyverno/kyverno #19204; langchain-ai/langchain #13577; leaperone/vibeface #837; lfdt-ibc/ibc-go #1701; Lightning-AI/pytorch-lightning #5256; Longhorn-Developers/UT-Registration-Plus #971; madmax983/force-rs #439; madmax983/glossa #456; madmax983/hitz #40; martinffx/miso #45; MathiasDevelopes/BeeHive #37; megaeth-labs/salt #169; Menci/Floway #842; meta/prophet #2747; MetaMask/metamask-extension #42594; microsoft/playwright #3182; microsoft/TypeScript #51387; milvus-io/talon #721; mooooorc/asset_db #129; n8n-io/n8n #9325; NeuralNomadsAI/CodeNomad #3028; nsgo-dev/nsgo-game #4006; NVIDIA/NemoClaw #2495; omnimux-ai/omnimux-client #991; open-telemetry/opentelemetry-collector #2138; open-telemetry/opentelemetry-go #985; open-telemetry/opentelemetry-go-compile-instrumentation #1434; opencollective/opencollective-api #12649; original-solutions/foundry #1899; owasp-dep-scan/dep-scan #672; pascalorg/editor #382; patroni/patroni #1306; PostHog/posthog #73327; PrefectHQ/prefect #17003; privateOmega/html-to-docx #312; pyro-ppl/pyro #2641; pyscript/pyscript #1338; pytest-dev/pyfakefs #787; python/mypy #7397; rancher/steve #607; RaspberryPiFoundation/blockly #10612; reflex-dev/fast-walk #2; rhinstaller/anaconda #2195; s3rj1k/ninit #9; shahin-bayat/lokl #8; StarCitizenTools/mediawiki-skins-Citizen #1190; superfly/flyctl #548; surveyjs/survey-creator #8237; sylr/go-libqd #5; szubster/dexhelper #11215; tact-lang/tact #2714; tahowallet/extension #406; tetratelabs/proxy-wasm-go-sdk #265; toeverything/blocksuite #4214; TRAPD-CLOUD/TRAPD-Agent #252; TrogonStack/trogonai #2142; tryethernal/ethernal #1271; tta-lab/ttal-cli #271; typescript-eslint/typescript-eslint #8977; Ullaakut/cameradar #284; useblocks/sphinx-needs #1443; vitest-dev/vitest #12165; XenitAB/go-oidc-middleware #110; xtermjs/xterm.js #5969; zeevdr/decree #3; zulip/zulip #23040 #21770
