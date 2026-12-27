import sys, json
sys.path.insert(0, 'just-func-python')  # a clone of justland/just-func-python
from justfunc.reader import read
from justfunc.evaluator import evaluate
from justfunc.env import setup_env
for src in ['["/",25,3,2]','["==",2,2,2]','["if",true,1]','["str","\'a\'","\'b\'"]','["str","a","b"]','["let",[["x",null]],"x"]','["str",["fn","f",[],1]]','{"a":["+",1,2]}','["list",1,2]']:
    try: print(src,'->',repr(evaluate(read(src), setup_env())))
    except Exception as e: print(src,'!!',type(e).__name__, e)
