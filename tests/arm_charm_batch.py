"""Mixed harvest appraisal now uses the native panel regression."""
import runpy
from pathlib import Path
runpy.run_path(str(Path(__file__).with_name("arm_charm_native_panel.py")))
