data = []
with open("input.txt") as f:
    for l in f.readlines():
        data.append(int(l.strip()))
        
res = []
res.append([data[0], 1])
for i in range(1, len(data)):
    exists = False
    for j in range(len(res)):
        if data[i] == res[j][0]:
            res[j][1] += 1
            exists = True
            break
    if not exists:
        res.append([data[i], 1])

res.sort(key=lambda x: -x[1])

print(res[0][0]*res[1][0]*res[2][0])
print(res[-1][0]*res[-2][0]*res[-3][0])