from collections import Counter
import math
c = Counter(map(int, open("input.txt").read().split())).most_common()
print(math.prod(k for k, _ in c[:3]), math.prod(k for k, _ in c[-3:]))