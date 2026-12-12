from pathlib import Path
import json,statistics,hashlib,time
p=Path('output/testing/epic01-prepared-clipping-private');a=p/'standalone-once';rows=[]
for l in (a/'microbenchmark.txt').read_text().splitlines():
 if 'PREPARED_MICROBENCH ' in l: rows.append(json.loads(l.split('PREPARED_MICROBENCH ',1)[1]))
assert len(rows)==12 and all(x['calls']==200000 for x in rows)
assert '11 passed; 0 failed; 1 ignored;' in (a/'correctness.txt').read_text()
s=[]
for mix in [100,75,25,0]:
 r=[x for x in rows if x['contained_percent']==mix];o=statistics.median(x['old_ns'] for x in r);n=statistics.median(x['candidate_ns'] for x in r);s.append(dict(contained_percent=mix,old_median_ns=o,candidate_median_ns=n,change_percent=100*(n/o-1)))
(a/'MICROBENCH.json').write_text(json.dumps(dict(rows=rows,summary=s,scope='bounded private kernel only; not frame gain',quiet_cpu_field_in_raw=False,parent_exclusive_short_cpu_window=True),indent=2))
x=json.loads((a/'RESULT.json').read_text());x.update(status='PASS_11_correctness_and1_diagnostic_only',summary_parser_correction='Initial parser incorrectly expected JSON at line start; preserved raw command logs; parsed PREPARED_MICROBENCH prefix without rerun',finish=time.time(),binary_sha256=hashlib.sha256((a/'kernel-tests').read_bytes()).hexdigest());(a/'RESULT.json').write_text(json.dumps(x,indent=2));print(json.dumps(s))
