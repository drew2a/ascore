# Working on ascore

## Everything in this repository is in English

The repository is public, and its readers may not know any other language.
Write in English whatever goes into it or onto its GitHub page: code,
comments, documentation, the journal in `notes/`, file and branch names,
commit messages, pull requests, issues and review comments. This holds when
the conversation that led to the change was in another language.

Text in another language is allowed only as test data, where the test needs it.

Before you commit, this command must print nothing except such test data:

```sh
git grep --untracked -nIP '\p{Cyrillic}'
```
