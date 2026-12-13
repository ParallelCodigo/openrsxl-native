"""Equivalent numeric workload; compare fresh files and separate process RSS."""
import argparse
from time import perf_counter
from openpyxl import Workbook, load_workbook
p=argparse.ArgumentParser();p.add_argument('mode',choices=['write','stream','read']);p.add_argument('path');p.add_argument('rows',nargs='?',type=int,default=100000);a=p.parse_args()
t=perf_counter()
if a.mode=='read':
    w=load_workbook(a.path,read_only=True);print('cells='+str(sum(sum(v is not None for v in row) for row in w['Sheet'].values)));w.close()
else:
    w=Workbook(write_only=a.mode=='stream');s=w.create_sheet('Sheet') if a.mode=='stream' else w.active
    for r in range(a.rows):s.append([r*10+c for c in range(10)])
    w.save(a.path)
print(f'seconds={perf_counter()-t:.6f}')
