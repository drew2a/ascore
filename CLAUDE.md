# Working on ascore

## The main rules

These three come before everything else in this file.

1. **The real world is always right.** Every hypothesis is checked on real
   data: repositories, commits and pull requests that people made. The check
   is done by a separate agent, not by the one that proposed the hypothesis,
   and that agent leans towards disagreeing. Its job is to find where the
   hypothesis fails.
2. **ascore is one number.** A new measure becomes a part of that number or
   it is not added. It is never a second number beside the score, and never
   a line of the report offered in place of a part of the score.
3. **When it does not work at once, state it as mathematics.** Write down the
   properties the answer must have, find the formula that has them, and prove
   or test each property. Then go back to rule 1.

## Everything in this repository is in English

The repository is public, and its readers may not know any other language.
Write in English whatever goes into it or onto its GitHub page: code,
comments, documentation, the journal in `notes/`, file and branch names,
commit messages, pull requests, issues and review comments. This holds when
the conversation that led to the change was in another language.

Before you commit, this command must print nothing:

```sh
LC_ALL=C.UTF-8 git grep --untracked -nIP '\p{Cyrillic}' -- ':/'
```
