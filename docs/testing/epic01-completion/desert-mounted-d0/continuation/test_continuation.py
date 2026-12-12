import unittest,json
from run_mounted_seven import verify_prior,CASES
class Controls(unittest.TestCase):
 def setUp(self):
  self.r={"source_manifest_sha256":"a","binary_sha256":"b"};self.p={"initial_fence":self.r.copy(),"cases":[{"index":6,"status":"FAILED"},{"index":7,"status":"UNRUN"}]}
 def test_original7_only(self):self.assertEqual([c["index"]for c in CASES],[7]);self.assertEqual(CASES[0]["shots"],[0,375,750,1125,1500]);self.assertEqual(CASES[0]["ticks"],1500)
 def test_valid(self):verify_prior(self.p,self.r)
 def test_retry_rejected(self):
  self.p["cases"][1]["status"]="FAILED"
  with self.assertRaises(RuntimeError):verify_prior(self.p,self.r)
 def test_source_rejected(self):
  self.r["source_manifest_sha256"]="different"
  with self.assertRaises(RuntimeError):verify_prior(self.p,self.r)
 def test_binary_rejected(self):
  self.r["binary_sha256"]="different"
  with self.assertRaises(RuntimeError):verify_prior(self.p,self.r)
 def test_missing_original_failure(self):
  self.p["cases"][0]["status"]="UNRUN"
  with self.assertRaises(RuntimeError):verify_prior(self.p,self.r)
if __name__=="__main__":unittest.main()
