// Copyright (c) The Bitcoin Core developers
// Distributed under the MIT software license, see the accompanying
// file COPYING or https://opensource.org/license/mit/.

use std::process::Command;

use crate::util::{commit_range, get_subtrees, LintResult};

pub fn lint_subtree() -> LintResult {
    // This only checks that the trees are pure subtrees, it is not doing a full
    // check with -r to not have to fetch all the remotes.
    // Skip an unchanged source-snapshot directory when its upstream history was
    // flattened; a change to that directory still requires subtree metadata.
    let commit_range = commit_range();
    let mut good = true;
    for subtree in get_subtrees() {
        let check = Command::new("test/lint/git-subtree-check.sh")
            .arg(subtree)
            .output()
            .expect("command_error");
        if check.status.success() {
            continue;
        }
        if String::from_utf8_lossy(&check.stderr).contains("is not a subtree") {
            let unchanged = Command::new("git")
                .args(["diff", "--quiet", &commit_range, "--", subtree])
                .status()
                .expect("command_error");
            if unchanged.code() == Some(0) {
                eprintln!("Skipping unchanged source-snapshot subtree {subtree}");
                continue;
            }
        }
        eprint!("{}", String::from_utf8_lossy(&check.stdout));
        eprint!("{}", String::from_utf8_lossy(&check.stderr));
        good = false;
    }
    if good {
        Ok(())
    } else {
        Err("".to_string())
    }
}

pub fn lint_scripted_diff() -> LintResult {
    if Command::new("test/lint/commit-script-check.sh")
        .arg(commit_range())
        .status()
        .expect("command error")
        .success()
    {
        Ok(())
    } else {
        Err("".to_string())
    }
}
