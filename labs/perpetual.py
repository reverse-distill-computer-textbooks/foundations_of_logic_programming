"""Prefix observations of a total finite binary stream generator."""
from itertools import product
import sys

def prefix(graph, state, n):
    bits=[]
    for _ in range(n):
        bit,state=graph[state]
        bits.append(str(bit))
    return ''.join(bits)

def test():
    for graph in product(product(range(2),range(3)),repeat=3):
        for start in range(3):
            for n in range(13):
                expect=''
                for k in range(n):
                    pos=start
                    for _ in range(k):
                        pos=graph[pos][1]
                    expect+=str(graph[pos][0])
                assert prefix(graph,start,n)==expect
                assert prefix(graph,start,n+1).startswith(expect)

if __name__=='__main__':
    if sys.argv[1:]==['--test']:
        test()
    else:
        print('stream prefix:',prefix(((0,1),(1,0)),0,10))
