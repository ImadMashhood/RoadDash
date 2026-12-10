"""Protect preserved milestone IDs/statuses and relative evidence links."""
import importlib.util
import json
import re
from pathlib import Path
import unittest
ROOT=Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location('roadmap_sync',ROOT/'tools/sync_progress.py')
sync=importlib.util.module_from_spec(spec);spec.loader.exec_module(sync)
class RoadmapTests(unittest.TestCase):
    def test_historical_tasks_and_evidence_are_not_lost(self):
        original=json.loads((ROOT/'docs/roadmap/MIGRATION_STATUS.json').read_text(encoding='utf-8'))['preserved_ids']
        current={}
        for source in sync.SOURCES:
            for line in source.read_text(encoding='utf-8').splitlines():
                match=sync.TASK.match(line)
                if match:
                    self.assertNotIn(match[2],current)
                    current[match[2]]=match[1]
        self.assertTrue(set(original).issubset(current))
        for id,status in original.items():
            if status=='x':self.assertEqual(current[id],'x',id)
        self.assertGreaterEqual(sum(id.startswith('V2-') for id in current),54)
        introduced=json.loads((ROOT/'docs/roadmap/MIGRATION_STATUS.json').read_text(encoding='utf-8'))['new_v2_ids']
        self.assertTrue(set(introduced).issubset(current))
    def test_archive_and_active_evidence_resolve_to_the_same_source(self):
        a=sync.render('- [ ] **X-01** proof [test](src/game.rs)',ROOT)
        b=sync.render('- [ ] **X-01** proof [test](../../src/game.rs)',ROOT/'docs/roadmap')
        self.assertEqual(a,b)
        self.assertIn('(../src/game.rs)',a)
    def test_index_has_both_current_and_historical_requirements(self):
        index=sync.checklist()
        self.assertIn('**V2-01-001**',index)
        self.assertIn('**P01-001**',index)
        self.assertIn('**P09-007**',index)
    def test_all_tasks_have_current_placement_and_completed_tasks_come_first(self):
        text=(ROOT/'README.md').read_text(encoding='utf-8')
        placement=json.loads((ROOT/'docs/roadmap/TASK_PLACEMENT.json').read_text(encoding='utf-8'))['parts']
        actual={};part=None;seen_open=False
        for line in text.splitlines():
            section=re.match(r'### Part (\d+) ',line)
            if section:part=section[1]
            match=sync.TASK.match(line)
            if not match:continue
            if match[1]==' ':
                seen_open=True
                self.assertNotEqual(part,'00')
            else:
                self.assertFalse(seen_open,match[2])
                self.assertEqual(part,'00')
            actual[match[2]]=part
        expected={id:part for part,value in placement.items() for id in value['task_ids']}
        self.assertEqual(actual,expected)
        before=json.loads((ROOT/'docs/roadmap/README_REORGANIZATION_STATUS.json').read_text(encoding='utf-8'))['statuses']
        self.assertTrue(set(before).issubset(actual))
        self.assertEqual(sync.SOURCES,[ROOT/'README.md'])

    def test_summary_counts_match_checkboxes(self):
        text=(ROOT/'README.md').read_text(encoding='utf-8')
        tasks=[sync.TASK.match(line) for line in text.splitlines() if sync.TASK.match(line)]
        done=sum(t[1]=='x' for t in tasks)
        self.assertIn(f'**{done} verified tasks complete; {len(tasks)-done} tasks remain open.**',text)
        placement=json.loads((ROOT/'docs/roadmap/TASK_PLACEMENT.json').read_text(encoding='utf-8'))['parts']
        for part,value in placement.items():
            status=f"{len(value['task_ids'])} "+('verified complete' if part=='00' else 'open')
            self.assertIn(f"| [{part}](#part-{part}) | {value['title']} | {status} |",text)

    def test_navigation_and_collapsible_sections_are_well_formed(self):
        text=(ROOT/'README.md').read_text(encoding='utf-8')
        rows=re.findall(r'^\| \[(\d+)\]\(#part-',text,re.M)
        self.assertEqual(len(rows),len(set(rows)))
        self.assertEqual(set(rows),{f'{i:02}' for i in range(17)})
        depth=0
        for line in text.splitlines():
            if '<details' in line:depth+=1
            if '</details>' in line:depth-=1
            self.assertGreaterEqual(depth,0)
        self.assertEqual(depth,0)
        self.assertNotRegex(sync.todo(),r'(?m)^- \[[ x]\]')
        self.assertIn('README.md',sync.todo())

    def test_every_open_requirement_has_one_matching_github_ticket(self):
        text=(ROOT/'README.md').read_text(encoding='utf-8')
        tracking=json.loads((ROOT/'docs/roadmap/GITHUB_TRACKING.json').read_text())
        open_tasks={m[2]:line for line in text.splitlines()
                    for m in [sync.TASK.match(line)] if m and m[1]==' '}
        self.assertEqual(set(open_tasks),set(tracking['tasks']))
        assigned=[]
        for package in tracking['work_packages']:
            assigned.extend(package['task_ids'])
            for id in package['task_ids']:
                self.assertEqual(tracking['tasks'][id]['issue_number'],package['number'])
        self.assertEqual(len(assigned),len(set(assigned)))
        self.assertEqual(set(assigned),set(open_tasks))
        for id,line in open_tasks.items():
            item=tracking['tasks'][id]
            self.assertIn(f"[Ticket #{item['issue_number']}]({item['url']})",line)
        completed=tracking.get('completed_task_ownership',{})
        self.assertTrue(set(completed).isdisjoint(open_tasks))
        verified={m[2] for line in text.splitlines()
                  for m in [sync.TASK.match(line)] if m and m[1]=='x'}
        self.assertTrue(set(completed).issubset(verified))
        self.assertEqual(tracking['counts']['verified_complete'],len(verified))
        self.assertEqual(tracking['counts']['open_requirements'],len(open_tasks))
        self.assertEqual(tracking['counts']['work_packages'],len(tracking['work_packages']))
        completed_packages=tracking.get('completed_work_packages',[])
        completed_assignments=[id for package in tracking['work_packages']+completed_packages
                               for id in package.get('completed_task_ids',[])]
        self.assertEqual(len(completed_assignments),len(set(completed_assignments)))
        self.assertEqual(set(completed_assignments),set(completed))
        for package in tracking['work_packages']+completed_packages:
            for id in package.get('completed_task_ids',[]):
                item=completed[id]
                self.assertEqual(item['issue_number'],package['number'])
                self.assertTrue(item['completed_date'])
                self.assertTrue((ROOT/item['evidence']).is_file())

    def test_consolidation_preserves_ownership_and_explicit_replacements(self):
        tracking=json.loads((ROOT/'docs/roadmap/GITHUB_TRACKING.json').read_text())
        placement=json.loads((ROOT/'docs/roadmap/TASK_PLACEMENT.json').read_text())['parts']
        packages=tracking['work_packages']
        epics=[p for p in packages if p.get('role')=='phase_epic']
        blockers=[p for p in packages if p.get('role')=='blocker']
        self.assertEqual({p['part']for p in epics},{f'{n:02}'for n in range(1,17)})
        self.assertEqual(len(epics),16)
        completed_packages=tracking.get('completed_work_packages',[])
        completed_blockers=[p for p in completed_packages if p.get('role')=='blocker']
        self.assertEqual({p['number']for p in blockers+completed_blockers},{68,83})
        for epic in epics:
            self.assertTrue(set(epic['task_ids']).issubset(placement[epic['part']]['task_ids']))
        active={p['number']for p in packages}
        retired=tracking['retired_work_packages']
        self.assertTrue(active.isdisjoint(p['number']for p in retired))
        old_ids={id for p in retired for id in p['task_ids']}
        additions=tracking.get('post_consolidation_requirements',{})
        self.assertTrue(set(additions).isdisjoint(old_ids))
        for id,record in additions.items():
            self.assertTrue(record['introduced_date'])
            self.assertTrue(record['reason'])
            self.assertIn(id,placement[record['part']]['task_ids'])
            self.assertEqual(record['issue_number'],
                             (tracking['tasks']|tracking.get('completed_task_ownership',{}))[id]['issue_number'])
        self.assertEqual(old_ids|set(additions),
                         {id for p in epics for id in p['task_ids']+p.get('completed_task_ids',[])})
        ownership=tracking['tasks']|tracking.get('completed_task_ownership',{})
        for old in retired:
            successors={ownership[id]['issue_number']for id in old['task_ids']}
            self.assertEqual(successors,set(old['successor_issue_numbers']))
            self.assertEqual(old['github_state_reason'],'not_planned')
        self.assertEqual(tracking['consolidation']['requirements_completed'],0)

if __name__=='__main__':unittest.main()
