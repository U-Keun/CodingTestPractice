# [Diamond V] 지그재그 - 28327 

[문제 링크](https://acmicpc.net/problem/28327) 

### 성능 요약

메모리: 17816 KB, 시간: 51 ms, 언어: Rust 2021, 점수: 100점

### 분류

조합론, 자료 구조, 수학, 집합과 맵, 트리를 사용한 집합과 맵

### 제출 일자

2026년 12월 18일 15:46:32

### 문제 설명

<p>길이가 $N$인 수열 $A_1, A_2, \ldots, A_N$이 주어진다. 이 수열에는 $1$부터 $N$까지의 정수가 모두 정확히 한 번씩 등장한다.</p>

<p>$A$의 부분수열이란, 수열 $A$에서 0개 이상의 원소를 제거해서 만든 수열을 뜻한다. 세 정수 $x, y, z$ ($1 \le x, y, z \le N$, $y \le z$)가 주어졌을 때, 다음 조건들을 만족하는 $A$ 의 부분수열이 가질 수 있는 최대 길이를 $f(x, y, z)$ 라 하자.</p>

<ol>
<li>부분수열에 들어간 원소들은 원래 위치가 $[y, z]$ 구간에 있어야 한다. 다시 말해, $A_y, A_{y + 1}, \ldots, A_z$ 의 원소들로만 부분수열을 구성할 수 있다.</li>
<li>부분수열의 모든 원소의 값은 $x$ 이하여야 한다.</li>
<li>부분수열은 <strong>지그재그 수열</strong>이어야 한다. 길이 $K$ 인 수열 $S_1, \ldots, S_K$ 가 <strong>지그재그 수열</strong> 이라는 것은, 각 $i$ ($1 \le i \le K-2$)에 대해 $S_i &lt; S_{i+1}$이라면 $S_{i+1} &gt; S_{i+2}$가, $S_i &gt; S_{i+1}$이라면 $S_{i+1} &lt; S_{i+2}$가 성립하는 것으로 정의한다. 구체적으로, 길이가 2 이하인 수열은 모두 지그재그 수열이다.</li>
</ol>

<p>길이가 0인 빈 수열은 위 세 조건을 모두 만족하기 때문에, 항상 $f(x, y, z) \geq 0$ 임에 유의하라.</p>

<p>$1 \le y \le z \le N$를 만족하는 모든 정수 $y, z$에 대해 $f(x, y, z)$를 모두 합한 값을 $g(x)$로 정의하자. $g(1), g(2), \ldots, g(N)$ 의 값을 모두 구하는 프로그램을 작성하여라.</p>

### 입력 

 <p>첫 번째 줄에 $N$이 주어진다.</p>

<p>두 번째 줄에 $A_1, \ldots, A_N$이 공백을 사이에 두고 주어진다.</p>

### 출력 

 <p>$N$개의 줄을 출력하라. 이 중 $i$ ($1 \le i \le N$)번째 줄에는 $g(i)$의 값을 출력하라.</p>

### 서브태스크

<div class="table-responsive"><table class="table table-bordered td-middle subtask-table" style="width: 100%;"><thead><tr><th style="width: 5%;">번호</th><th style="width: 5%;">배점</th><th style="width: 90%;">제한</th></tr></thead><tbody><tr data-subtask-id="1"><td>1</td><td>10</td><td class="subtask-body"><p>$N \le 15$.</p>
</td></tr><tr data-subtask-id="2"><td>2</td><td>13</td><td class="subtask-body"><p>$N \le 100$.</p>
</td></tr><tr data-subtask-id="3"><td>3</td><td>17</td><td class="subtask-body"><p>$N \le 500$.</p>
</td></tr><tr data-subtask-id="4"><td>4</td><td>22</td><td class="subtask-body"><p>$N \le 5\,000$.</p>
</td></tr><tr data-subtask-id="5"><td>5</td><td>38</td><td class="subtask-body"><p>추가 제약 조건 없음.</p>
</td></tr></tbody></table></div>

