Finding: loader.php copy() failed because php/lib is not tracked in a clean clone.
Fix: the test makes php/lib when absent and removes it after. php/gate.sh passes.
