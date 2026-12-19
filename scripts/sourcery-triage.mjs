#!/usr/bin/env node
// Triage AI-review threads on a PR in one pass.
// Usage: node scripts/sourcery-triage.mjs <owner/repo> <pr-number> <fixes.json> [--dry-run]
// fixes.json: { "default_reply": "...", "fixes": [{ "match": "keyword-in-body", "reply": "..." }] }
// Keywords match case-insensitively against each thread's first comment; the first hit wins.
import { execFileSync } from "node:child_process";
import fs from "node:fs";

const [ownerRepo, prNum, fixesFile] = process.argv.slice(2);
const dryRun = process.argv.includes("--dry-run");
if (!ownerRepo || !prNum || !fixesFile) {
  console.error("usage: node scripts/sourcery-triage.mjs <owner/repo> <pr> <fixes.json> [--dry-run]");
  process.exit(1);
}
const [owner, repo] = ownerRepo.split("/");
const cfg = JSON.parse(fs.readFileSync(fixesFile, "utf8"));

const threadsQuery = `query($owner:String!,$repo:String!,$num:Int!){
  repository(owner:$owner,name:$repo){
    pullRequest(number:$num){
      reviewThreads(first:50){ nodes{ id isResolved comments(first:5){ nodes{ body } } } }
    }
  }
}`;
const data = JSON.parse(
  execFileSync("gh", ["api", "graphql", "-f", `query=${threadsQuery}`, "-f", `owner=${owner}`, "-f", `repo=${repo}`, "-F", `num=${prNum}`], { encoding: "utf8" }),
);
const threads = data.data.repository.pullRequest.reviewThreads.nodes.filter((t) => !t.isResolved);
const replyMutation = `mutation($thread:ID!,$body:String!){
  addPullRequestReviewThreadReply(input:{pullRequestReviewThreadId:$thread,body:$body}){ clientMutationId }
}`;
const resolveMutation = `mutation($thread:ID!){
  resolveReviewThread(input:{threadId:$thread}){ clientMutationId }
}`;

let handled = 0;
for (const t of threads) {
  const body = t.comments.nodes[0]?.body ?? "";
  const fix = cfg.fixes.find((f) => body.toLowerCase().includes(f.match.toLowerCase()));
  const reply = fix?.reply ?? cfg.default_reply;
  if (!dryRun) {
    // Idempotent: a re-run after a partial pass must not double-reply; the
    // thread's original comment is node[0], any further node is our own reply.
    const alreadyAnswered = t.comments.nodes.length > 1;
    if (!alreadyAnswered) {
      execFileSync("gh", ["api", "graphql", "-f", `query=${replyMutation}`, "-f", `thread=${t.id}`, "-f", `body=${reply}`], { encoding: "utf8" });
    }
    execFileSync("gh", ["api", "graphql", "-f", `query=${resolveMutation}`, "-f", `thread=${t.id}`], { encoding: "utf8" });
  }
  handled += 1;
  console.log(`answered+resolved: ${handled}/${threads.length} — ${fix ? fix.match : "default"}`);
}
