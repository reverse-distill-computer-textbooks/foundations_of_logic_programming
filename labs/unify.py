"""First-order terms: integers are variables; tuples are constructor applications."""
import sys
from itertools import product

def apply(term, env):
    if isinstance(term, int):
        return apply(env[term], env) if term in env else term
    return (term[0], *(apply(a, env) for a in term[1:]))

def occurs(x, t):
    return x == t if isinstance(t, int) else any(occurs(x, a) for a in t[1:])

def unify(eqs):
    pending, env = list(eqs), {}
    while pending:
        a, b = (apply(t, env) for t in pending.pop())
        if a == b:
            continue
        if isinstance(b, int) and not isinstance(a, int):
            a, b = b, a
        if isinstance(a, int):
            if occurs(a, b):
                return None
            env[a] = b
        elif a[0] == b[0] and len(a) == len(b):
            pending.extend(zip(a[1:], b[1:]))
        else:
            return None
    return env

def test():
    a,b=('a',),('b',)
    assert unify([(0,('f',1)), (1,0)]) is None
    terms=[0,1,a,b,('f',0),('f',1),('f',a),('f',b)]
    ground=[a,b,('f',a),('f',b),('f',('f',a)),('f',('f',b))]
    for l,r in product(terms,repeat=2):
        answer=unify([(l,r)])
        oracle=any(apply(l,dict(enumerate(v)))==apply(r,dict(enumerate(v))) for v in product(ground,repeat=2))
        assert (answer is not None)==oracle
        if answer is not None:
            assert apply(l,answer)==apply(r,answer)

if __name__=='__main__':
    if sys.argv[1:]==['--test']:
        test()
    else:
        print('finite cycle rejected:', str(unify([(0,('f',1)),(1,0)]) is None).lower())
