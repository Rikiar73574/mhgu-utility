"""Appraisal feedback and native restoration share the native-panel transaction fixture."""
import runpy
from pathlib import Path
runpy.run_path(str(Path(__file__).with_name("arm_charm_native_panel.py")))
