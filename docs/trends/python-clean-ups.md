# Five Python clean-ups

Each chart shows one repository from a year before a known restructuring to a year after it, one point a month. The orange line marks it. The vertical axis is the change since the first point of the chart; no chart prints a score, and the charts cannot be compared with one another.

The five were chosen by the titles of their pull requests, and the expected direction of each was written down before anything was measured. The table gives the pull request itself, measured against the commit before it, and then the month it falls in.

| Repository | What the maintainers did | Expected | The change itself | Its month | Largest other monthly move |
| --- | --- | --- | --- | --- | --- |
| python/mypy | [Untangled most of a cycle of 47 modules](https://github.com/python/mypy/pull/7397) | up | +525 | +1314 | +246 |
| PrefectHQ/prefect | Removed circular imports in [two](https://github.com/PrefectHQ/prefect/pull/17003) [pull requests](https://github.com/PrefectHQ/prefect/pull/17031) | up | +108 and −2 | +325 | +513 |
| zulip/zulip | [Split one large module, `zerver/lib/actions.py`](https://github.com/zulip/zulip/pull/21770) | up | −91 | −87 | −532 |
| home-assistant/core | [Fixed circular imports in the core integrations](https://github.com/home-assistant/core/pull/111875) | up a little | +4 | −205 | +67 |
| langchain-ai/langchain | [Moved `langchain_core` into its own package](https://github.com/langchain-ai/langchain/pull/13577) | flat | +89 | +405 | −3186 |

The three that removed cycles went up by themselves. In Home Assistant the rise was 4 points, and another change of the same month took 151. The two that moved code between files did not go as expected. Only in mypy is the marked month the largest move on the chart for the expected reason.

## python/mypy

![Architecture trend of python/mypy](python-clean-ups/mypy.svg)

Two things happened in August 2019. The mypyc repository was merged in on the 21st, worth 821 points, and the cycle was untangled on the 27th, worth 525. The label on the chart names the larger one.

## PrefectHQ/prefect

![Architecture trend of PrefectHQ/prefect](python-clean-ups/prefect.svg)

The first pull request took the cycles from 208 to 49. The fall and the rise in the spring of 2024 are a compatibility layer for pydantic 2 and its rewrite: the layer added 248 cycles, and the rewrite removed 249.

## zulip/zulip

![Architecture trend of zulip/zulip](python-clean-ups/zulip.svg)

One module became 37 files more, and the cycles stayed at 821. The new files import one another and the same neighbours, so modularity and coupling fell. A file that is too large is not something ascore measures. The fall in February 2023 is a move of the front-end tests into a directory called `tests`, where ascore no longer counts them as code.

## home-assistant/core

![Architecture trend of home-assistant/core](python-clean-ups/core.svg)

The pull request removed 7 of 73 cycles in a tree of 6,800 files. The fall in the same month has another cause. On 17 March 2024 `helpers/network.py` stopped reaching the cloud integration through `hass.components`, which ascore cannot see, and began to import it inside a function. The files in cycles that count half went from 307 to 426. The dependency was there before; it became visible.

## langchain-ai/langchain

![Architecture trend of langchain-ai/langchain](python-clean-ups/langchain.svg)

The repository was a month old at the start of the chart, and its first months swing for that reason. The rise in March 2024 is mostly two pull requests that made the imports of the community package direct.

The charts were measured on 2026-12-16 by a build of ascore made before release 0.5.0, `score_version` 5, with `tools/history/history.py`. The numbers behind them are in `notes/calibration/python/cleanup-charts/`.
