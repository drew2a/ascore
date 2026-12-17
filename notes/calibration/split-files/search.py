"""Merged pull requests by title, with the stars and the language of the repository."""
import json, subprocess, re, sys, time
Q='''query($q:String!,$c:String){search(query:$q,type:ISSUE,first:40,after:$c){issueCount pageInfo{hasNextPage endCursor}
nodes{... on PullRequest{number title mergedAt changedFiles additions deletions mergeCommit{oid} baseRefName
repository{nameWithOwner stargazerCount isFork diskUsage primaryLanguage{name}}}}}}'''
def gql(q,c=None):
    a=["gh","api","graphql","-f","query="+Q,"-f","q="+q]+(["-f","c="+c] if c else [])
    for i in range(4):
        r=subprocess.run(a,capture_output=True,text=True)
        if r.returncode==0: return json.loads(r.stdout)["data"]["search"]
        time.sleep(15)
    print("fail",q,r.stderr[:200]); return None
phrases=['"split up"','"break up"','"split into modules"','"split into files"','"split into multiple files"','"split into separate files"','"split monolithic"','"split god file"','"split utils"','"split helpers"','"split types"','"refactor split"','"split file"','"split module"','"break apart"','"split large"','"split out"','"split by domain"']
import concurrent.futures as cf
def run(job):
    lang,p,years=job; got=[]; c=None
    for page in range(4):
        d=gql(f"is:pr is:merged in:title {p} language:{lang} merged:{years}",c)
        if not d: break
        got+=[n for n in d["nodes"] if n and n.get("mergeCommit")]
        if not d["pageInfo"]["hasNextPage"]: break
        c=d["pageInfo"]["endCursor"]
    return job,got
jobs=[(l,p,y) for l in ("TypeScript","Python","JavaScript") for p in phrases for y in ("2016-01-01..2022-12-31","2023-01-01..2025-06-30","2025-07-01..2026-12-15")]
rows={}
with cf.ThreadPoolExecutor(3) as pool:
    for job,got in pool.map(run,jobs):
        for n in got: rows[(n["repository"]["nameWithOwner"],n["number"])]=n
        print(*job,len(got),len(rows),flush=True)
        json.dump(list(rows.values()),open(sys.argv[1],"w"))
