data = {}
with open("input.txt") as f:
    for l in map(int, f.read().split()):
        if l in data:
            data[l] += 1
        else:
            data.update({l: 0})

data = sorted(data.items(), key=lambda x: x[1], reverse=True)

print(f"{data[0][0]*data[1][0]*data[2][0]}\n{data[-1][0]*data[-2][0]*data[-3][0]}")