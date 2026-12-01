data = []
with open("input.txt") as f:
    lines = f.readlines()
    data.append([int(lines[0].strip()), 0])
    for l in range(1, len(lines)):
        exists = False
        for n in data:
            if n[0] == int(lines[l].strip()):
                n[1] +=1
                exists = True
                break
        if not exists:
            data.append([int(lines[l].strip()), 0])

data.sort(key=lambda x: -x[1])

print(data[0][0]*data[1][0]*data[2][0])
print(data[-1][0]*data[-2][0]*data[-3][0])