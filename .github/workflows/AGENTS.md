A workflow is a program that GitHub runs by itself when something happens in a repository, and the one here makes merged texts public.

A repository is where Git keeps a project with all its versions. A person merges a proposal in the private repository, and `publish.yml` copies the result to the public repository. In the file, a colon stands between a name and its value. An indented line belongs to the less indented one above it.

# Name

```yaml
name: publish
```

This is the title under which GitHub lists the runs of the program. A run is one execution from start to end. Without the line, the program would work just the same, but the list would show the path of the file, and a person would recognise it less easily.

# Start

```yaml
on:
  push:
    branches: [public]
```

`on` says what starts a run. Here it is a push, an upload of new versions, to the branch `public`. A branch is a name for the newest version, and a merge into it counts as a push. Without `branches`, every uploaded draft would start a run as well. Without `on`, GitHub would reject the file.

# Permission

```yaml
permissions:
  contents: read
```

GitHub gives every run a password of its own for the repository in which it runs. With these lines, the password can read the `contents`, which are the files and their history, and can change nothing. Without them, the settings of the repository would decide, and they may allow more. Then a mistake in the program could damage the original.

# Concurrency

```yaml
concurrency: publish
```

Two runs that carry the same word here never work at the same time, so the second waits for the first. Without the line, two quick merges could start two runs side by side. If the one with the older version came last, GitHub would refuse it, and a person would see a failure although everything is published.

# Job

```yaml
jobs:
  copy:
    if: github.event.repository.private
```

A job is a piece of work, here called `copy`, and without one GitHub would reject the file. `if` lets it run only in a private repository. The public one receives this file, too, and so does everybody who copies it. Without `if`, the job could start there and would fail, because it has no key for the upload.

GitHub fills in `github.event.repository.private`. The value is true if the repository that received the push is private, and false if it is public. If it were missing, that would count as false, and the job would never run. If the name of the private repository stood here instead, everybody could read it.

# Machine

```yaml
    runs-on: ubuntu-latest
    timeout-minutes: 5
```

`runs-on` orders a fresh computer from GitHub with the system Ubuntu, and after the run it is thrown away. Without this line, GitHub would reject the file. `timeout-minutes` stops the job after five minutes. Without it, a job that hangs could go on for six hours, and the next publication would have to wait for it.

# Environment

```yaml
    environment: publication
```

An environment is a set of rules and secrets that a person keeps in the settings on GitHub. A secret in it reaches only a job that names this environment, and the one named here is `publication`. Without the line, a key that is kept there would not arrive, and the last step could not open the public repository.

# Fetch

```yaml
    steps:
      - name: fetch
        run: git clone --bare --single-branch --branch public "https://x:$TOKEN@github.com/$GITHUB_REPOSITORY" words
```

`steps` lists what the job does, one after the other, and if one step fails, the rest do not run. `run` holds a command. This one downloads the branch `public` with its whole history into a folder called `words`. Thanks to `--single-branch`, drafts on other branches stay behind. Without this step, the fresh computer would have nothing to publish.

`$GITHUB_REPOSITORY` stands for the account and the name of the repository in which the run takes place, here the private repository. GitHub gives every run this value, so it needs no line of its own. If it were missing, the address would be incomplete and the download would fail. If the name itself stood here, everybody could read it.

## Password

```yaml
        env:
          TOKEN: ${{ github.token }}
```

`env` gives a value a name that the command can use. `$TOKEN` in the command stands for the password of this run, and GitHub fills it in where `${{ github.token }}` stands. The repository is private, so without the password GitHub would refuse the download. The file itself contains no password, so it can be published.

# Compare

```yaml
      - name: compare
        run: test "$(git -C words log --min-parents=1 --format='%al %cl' public | sort -u)" = "$MERGE"
```

A commit is one recorded version. It names two e-mail addresses: that of its author and that of whoever recorded it. The command takes the part before the `@` from both and collects these pairs from all commits except the first. Then it compares them with `MERGE`.

If any other pair turns up, the run stops. Without this step, a private address in a commit could become public unnoticed. What follows the `@` is not compared, so an address that differs only there would pass.

## Merge

```yaml
        env:
          MERGE: ${{ github.repository_owner_id }}+${{ github.repository_owner }} noreply
```

This is the one pair that is allowed. The first part comes from the address that GitHub gives the account, so it reveals no private one. The second comes from GitHub's own, which stands in a commit made on the website. Without these lines, every run would stop. The check finds mistakes but no forgery, because Git believes any address.

GitHub fills in two values here. `github.repository_owner_id` is the number of the account that owns the repository, and `github.repository_owner` is its name. Joined by a plus sign, they give the first part. If one were missing, the pair would match no commit, and every run would stop. If they were written out, the file would name the account.

# Count

```yaml
      - name: count
        run: test "$(git -C words rev-list --count --max-parents=0 public)" = 1
```

A first commit is one that has no commit before it, and the comparison skips it. Normally a history has only one. But if a person joins a second history to it, that one brings a first commit of its own, and the comparison skips this one, too.

This command counts the first commits, and unless there is exactly one, the run stops. Without this step, a private address in an added first commit could become public unnoticed, although the comparison found nothing wrong.

# Unlock

```yaml
      - name: unlock
        run: umask 077; echo "$KEY" > key; echo "$HOST" > host
```

This step writes two files for the upload. `key` opens the public repository, and `host` tells the computer how to recognise GitHub. `umask 077` makes both readable only for the account that runs the job. Without it, `ssh`, the program that makes the connection, would reject the key as badly protected. Without the step, the upload would fail.

## Key

```yaml
        env:
          KEY: ${{ secrets.KEY }}
```

`secrets.KEY` fetches a private key, which works like a password, from the settings on GitHub. The run's password is not enough, because it holds only for the private repository. Without this line, `key` would be empty, and the public repository would refuse the upload. If the key itself stood here, everybody could read it and change the public repository.

## Host

```yaml
          HOST: github.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl
```

This is GitHub's public key, which everybody may know. Only the real GitHub has the private key that belongs to it, so the computer notices if another one pretends to be GitHub. Without the line, `host` would be empty. Then the computer would have to know GitHub's key from elsewhere, or the upload would stop.

# Look

```yaml
      - name: look
        working-directory: words
        run: |
          test "$(git rev-list --count main ^copy)" = 2
          test "$(git rev-list --objects main ^copy | grep -cF .why)" = 0
```

The program has looked at everything already. These two lines ask Git once more without it. Exactly two new commits may leave, one with the sentences and one with the pages, and no name in them may hold `.why`. If one of the counts is another one, the job stops and sends nothing.

# Push

```yaml
      - name: push
        run: git -C words push "ssh://github.com/$GITHUB_REPOSITORY_OWNER/$GITHUB_REPOSITORY_OWNER" public:main
```

This is the publication. It uploads the branch `public` from the folder `words` to the public repository, where it is called `main`. The commits arrive unchanged, so they have the same hash, a number calculated from their content. If `main` contains a commit that is missing here, Git refuses and overwrites nothing. Without this step, nothing new would appear.

`$GITHUB_REPOSITORY_OWNER` stands for the name of the account that owns the private repository, and GitHub gives it to every run. It appears twice, because the public repository belongs to the same account and is called the same as the account. If the value were missing, the address would lead nowhere, and the upload would fail.

## Connection

```yaml
        env:
          GIT_SSH_COMMAND: ssh -l git -i ../key -o IdentitiesOnly=yes -o UserKnownHostsFile=../host
```

This line tells Git how to start `ssh`. `-i ../key` names the key, `IdentitiesOnly` allows no other, and `UserKnownHostsFile` names the file `host`. The two dots lead out of `words`, because both files lie beside it. Without the line, `ssh` would look for a key in its usual place, find none, and GitHub would refuse the upload.

`-l git` says under which name `ssh` logs in, and at GitHub this name is `git` for everybody. Without it, `ssh` would use the name of the account that runs the job on the fresh computer, and GitHub would refuse the upload.
