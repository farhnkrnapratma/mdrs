import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

type IconNode = [string, Record<string, string>];

const root = join(import.meta.dir, "..");
const modules = join(root, "node_modules");
const out = join(root, "src/icons");
const read = (path: string) => JSON.parse(readFileSync(join(modules, path), "utf8"));

const lucide = read("lucide-static/icon-nodes.json") as Record<string, IconNode[]>;
const lines = Object.keys(lucide)
  .sort()
  .map((name) => {
    const inner = lucide[name]
      .map(([tag, attrs]) => {
        const attributes = Object.entries(attrs)
          .filter(([key]) => key !== "key")
          .map(([key, value]) => ` ${key}="${value}"`)
          .join("");
        return `<${tag}${attributes}/>`;
      })
      .join("");
    return `${name}\t${inner}`;
  });

const bootstrap = Object.keys(read("bootstrap-icons/font/bootstrap-icons.json")).sort();

mkdirSync(out, { recursive: true });
writeFileSync(join(out, "lucide.txt"), `${lines.join("\n")}\n`);
writeFileSync(join(out, "bootstrap.txt"), `${bootstrap.join("\n")}\n`);
console.log(`lucide: ${lines.length} icons, bootstrap: ${bootstrap.length} names`);
