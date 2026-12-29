use std::io::{ self, Read };
use std::collections::VecDeque;

macro_rules! next {
    ($it: expr, $t: ty) => {
        $it.next().unwrap().parse::<$t>().unwrap()
    };
}

const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
const NONE: usize = usize::MAX;

struct Board {
    grid: Vec<Vec<u8>>,
    rows: usize,
    cols: usize,
    start: (usize, usize),
    stars: Vec<(usize, usize)>,
}

impl Board {
    fn new(grid: Vec<Vec<u8>>, rows: usize, cols: usize) -> Self {
        let mut start = (0, 0);
        let mut stars = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                match grid[r][c] {
                    b'O' => start = (r, c),
                    b'*' => stars.push((r, c)),
                    _ => {}
                }
            }
        }
        Board { grid, rows, cols, start, stars }
    }
    fn roll(&self, r: usize, c: usize, dir: (isize, isize)) -> (usize, usize) {
        let mut r = r;
        let mut c = c;
        loop {
            let Some(nr) = r.checked_add_signed(dir.0) else { break };
            let Some(nc) = c.checked_add_signed(dir.1) else { break };
            if nr == self.rows || nc == self.cols || self.grid[nr][nc] == b'#' { break; }
            r = nr; c = nc;
        }
        (r, c)
    }
    fn id(&self, r: usize, c: usize) -> usize { r * self.cols + c }
    fn build_graph(&self) -> Vec<Vec<usize>> {
        let mut q = VecDeque::new();
        let mut visited = vec![false; self.rows * self.cols];
        let mut graph: Vec<Vec<usize>> = vec![Vec::new(); self.rows * self.cols];
        let s = self.id(self.start.0, self.start.1);
        q.push_back(s);
        visited[s] = true;
        while let Some(x) = q.pop_front() {
            let r = x / self.cols;
            let c = x % self.cols;
            for i in 0..4 {
                let (nr, nc) = self.roll(r, c, DIRS[i]);
                let new_id = self.id(nr, nc);
                if new_id == x { continue; }
                graph[x].push(new_id);
                if visited[new_id] { continue; }
                visited[new_id] = true;
                q.push_back(new_id);
            }
        }
        graph
    }
    fn find_stars(&self, comp: &[usize]) -> Vec<(Option<usize>, Option<usize>)> {
        let mut list = Vec::new();
        for &star in &self.stars {
            let l = self.roll(star.0, star.1, DIRS[3]);
            let d = self.roll(star.0, star.1, DIRS[0]);
            let get = |p: (usize, usize)| {
                let x = comp[self.id(p.0, p.1)];
                if x == NONE { None } else { Some(x) }
            };
            list.push((get(l), get(d)));
        }
        list
    }
}

fn dfs(u: usize, graph: &[Vec<usize>], visited: &mut [bool], order: &mut Vec<usize>) {
    visited[u] = true;
    for &nbd in &graph[u] {
        if visited[nbd] { continue; }
        dfs(nbd, graph, visited, order);
    }
    order.push(u);
}

fn dfs2(u: usize, rev: &[Vec<usize>], comp: &mut [usize], id: usize) {
    comp[u] = id;
    for &nbd in &rev[u] {
        if comp[nbd] < NONE { continue; }
        dfs2(nbd, rev, comp, id);
    }
}

fn scc(graph: &[Vec<usize>], starts: &[usize]) -> (Vec<usize>, usize) {
    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    for &s in starts {
        if !visited[s] {
            dfs(s, &graph, &mut visited, &mut order);
        }
    }
    let mut rev = vec![Vec::new(); graph.len()];
    for u in 0..graph.len() {
        for &v in &graph[u] {
            rev[v].push(u);
        }
    }
    
    let mut comp = vec![NONE; graph.len()];
    let mut count = 0;
    for &u in order.iter().rev() {
        if comp[u] != NONE { continue; }
        dfs2(u, &rev, &mut comp, count);
        count += 1;
    }
    
    (comp, count)
}

fn reachability(graph: &[Vec<usize>], comp: &[usize], count: usize) -> Vec<Vec<bool>> {
    let mut dag = vec![Vec::new(); count];
    for u in 0..graph.len() {
        for &v in &graph[u] {
            if comp[u] == comp[v] { continue; }
            dag[comp[u]].push(comp[v]);
        }
    }
    let mut reach = vec![vec![false; count]; count];
    for x in 0..count {
        let mut order = Vec::new(); // 버림
        dfs(x, &dag, &mut reach[x], &mut order);
    }
    reach
}
fn build_logic(opt: &[Option<usize>], reach: &[Vec<bool>]) -> Vec<Vec<usize>> {
    let mut logic = vec![Vec::new(); opt.len()];
    for a in 0..opt.len() {
        let Some(x) = opt[a] else {
            logic[a].push(a ^ 1);
            continue;
        };
        for b in (a + 1)..opt.len() {
            if a / 2 == b / 2 { continue; }
            let Some(y) = opt[b] else { continue };
            if reach[x][y] || reach[y][x] { continue; }
            logic[a].push(b ^ 1);
            logic[b].push(a ^ 1);
        }
    }
    logic
}

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut it = buf.split_ascii_whitespace();
    
    let h: usize = next!(it, usize);
    let w: usize = next!(it, usize);
    
    let grid: Vec<Vec<u8>> = (0..h)
        .map(|_| it.next().unwrap().as_bytes().to_vec())
        .collect();
        
    let board = Board::new(grid, h, w);
    let graph = board.build_graph();
    let s = board.id(board.start.0, board.start.1);
    
    let (comp, count) = scc(&graph, &[s]);
    
    let reach = reachability(&graph, &comp, count);
    let mut opt = Vec::new();
    for (h, v) in board.find_stars(&comp) {
        opt.push(h);
        opt.push(v);
    }
    
    let logic = build_logic(&opt, &reach);
    let all: Vec<usize> = (0..logic.len()).collect();
    let (lcomp, _) = scc(&logic, &all);
    
    for i in 0..board.stars.len() {
        if lcomp[2 * i] == lcomp[2 * i + 1] {
            println!("NO");
            return;
        }
    }
    println!("YES");
}