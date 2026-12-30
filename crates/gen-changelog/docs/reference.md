# Command reference

Every command and option of `gen-changelog`. The [guide](guide.md) says what they do to the change log, and `gen-changelog <command> --help` prints the same options.

## `generate` - Generate Changelog

Creates a changelog file based on your repository's commit history.

```bash
gen-changelog generate [OPTIONS]
```

### Options

| Option                              | Description                                                                                                | Default                 |
| ----------------------------------- | ---------------------------------------------------------------------------------------------------------- | ----------------------- |
| `-n, --next-version <NEXT_VERSION>` | Version number for unreleased changes                                                                      | -                       |
| `-r, --releases <RELEASES>`         | Number of releases (level 2 headings) to include                                                           | All                     |
| `-c, --config-file <CONFIG_FILE>`   | Path to a configuration file                                                                               | -                       |
| `--repository-dir <REPOSITORY_DIR>` | Path to the git repository                                                                                 | `.` (current directory) |
| `-d, --display-summaries`           | Show commit summaries in output                                                                            | -                       |
| `--add-groups <ADD_GROUPS>`         | Include an additional commit group by name; repeat for each group                                          | -                       |
| `--remove-groups <REMOVE_GROUPS>`   | Exclude a commit group by name; repeat for each group                                                      | -                       |
| `-p, --package <PACKAGE>`           | Generate the change log for one package of a workspace                                                     | -                       |
| `-S, --no-save`                     | Do not write the change log file                                                                           | -                       |
| `-s, --show`                        | Print the change log to standard output                                                                    | -                       |
| `--name <NAME>`                     | Name of the change log file                                                                                | `CHANGELOG.md`          |
| `--include-merge-commits`           | Include merge commits in the change log                                                                    | -                       |
| `--include-unrecognised-commits`    | List commits with an unrecognised type, and commits that are not conventional commits, under Miscellaneous | -                       |
| `--entry-prefix <ENTRY_PREFIX>`     | What an entry shows of the `type(scope):` prefix: `full`, `scope` or `none`                                | `full`                  |
| `--keep-earlier-releases`           | With a package, write the releases before its own tags even if no commit relates to it                     | -                       |
| `--yanked-file <YANKED_FILE>`       | List of yanked versions to mark in the change log; `yanked.toml` is read when it is there                  | `yanked.toml`           |

The next version is a semantic version without a prefix, such as `1.2.3` or `1.3.0-rc.1`; any other value is rejected with an error and nothing is written. When the next version is not greater than the latest release in the change log, the change log is still generated and a warning is printed.

### Examples

Generate a changelog for the current repository:
```bash
gen-changelog generate
```

Generate with a specific next version:
```bash
gen-changelog generate --next-version "2.1.0"
```

Limit to the last 3 releases and show commit summaries:
```bash
gen-changelog generate --releases 3 --display-summaries
```

## `config` - Configuration Management

Manage configuration settings for gen-changelog.

```bash
gen-changelog config [OPTIONS]
```

### Options

| Option              | Description                        | Default              |
| ------------------- | ---------------------------------- | -------------------- |
| `-s, --save`        | Save current configuration to file | -                    |
| `-f, --file <FILE>` | Configuration file name            | `gen-changelog.toml` |
| `-p, --show`        | Display current configuration      | -                    |

### Examples

Show the current configuration:
```bash
gen-changelog config --show
```

Save configuration to the default file:
```bash
gen-changelog config --save
```

Save configuration to a custom file:
```bash
gen-changelog config --save --file my-config.toml
```

## The help text

```bash
gen-changelog --help
```

```
Generate a change log based on the git commits compatible
with keep-a-changelog and using conventional commits to categorise commits.

Usage: gen-changelog [OPTIONS] [COMMAND]

Commands:
  generate  Generate Changelog
  config    Configuration management
  help      Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose...  Increase logging verbosity
  -q, --quiet...    Decrease logging verbosity
  -h, --help        Print help
  -V, --version     Print version
```

## Logging

Warnings and errors are printed to standard error by default, for example when the repository has no GitHub remote and the change log is written without links. Control the output with the logging options:

- `-v, --verbose`: Show more (can be used multiple times): `-vv` adds debug messages and `-vvv` trace messages
- `-q, --quiet`: Show less: `-q` shows errors only and `-qq` shows nothing

## Getting help

For command-specific help, use:

```bash
gen-changelog <command> --help
```

For general help and available commands:

```bash
gen-changelog --help
```
