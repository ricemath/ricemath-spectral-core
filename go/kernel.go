package spectralcore

// The steps of the fast transform: radix 2, 3 and 5, and Bluestein's method
// for other lengths. This is the port of the crate-internal code of
// src/kernel.rs.

import (
	"math"
	"math/bits"
)

// source gives the samples of a transform: item i is get(offset + i*stride).
type source[T Float] struct {
	get    func(int) Complex[T]
	offset int
	stride int
}

// newSource is a source that reads every sample of get.
func newSource[T Float](get func(int) Complex[T]) source[T] {
	return source[T]{get: get, offset: 0, stride: 1}
}

// at gives sample i.
func (s source[T]) at(i int) Complex[T] { return s.get(s.offset + i*s.stride) }

// mulInt gives a*b for a, b >= 0, and false when the product does not fit in an int.
func mulInt(a, b int) (int, bool) {
	if a < 0 || b < 0 {
		return 0, false
	}
	hi, lo := bits.Mul64(toU64(a), toU64(b))
	if hi != 0 || lo > math.MaxInt {
		return 0, false
	}
	return toInt(lo), true
}

// toU64 is v for v >= 0, and 0 for a negative v.
func toU64(v int) uint64 {
	if v < 0 {
		return 0
	}
	return uint64(v)
}

// toInt is v, or the largest int when v does not fit.
func toInt(v uint64) int {
	if v > math.MaxInt {
		return maxInt
	}
	return int(v)
}

// maxInt is the largest int.
const maxInt = int(^uint(0) >> 1)

// satMul is a*b, or maxInt when it does not fit.
func satMul(a, b int) int {
	if v, ok := mulInt(a, b); ok {
		return v
	}
	return maxInt
}

// satAdd is a+b, or maxInt when it does not fit.
func satAdd(a, b int) int {
	if a > maxInt-b {
		return maxInt
	}
	return a + b
}

// root is e^(-+2 pi i index / n), exact at multiples of a quarter turn.
func root[T Float](index, n int, direction Direction) Complex[T] {
	zero, one := T(0), T(1)
	side := -one
	if direction == DirectionInverse {
		side = one
	}
	four, fits := mulInt(index, 4)
	two, fitsTwo := mulInt(index, 2)
	switch {
	case index == 0:
		return NewComplex(one, zero)
	case fitsTwo && two == n:
		return NewComplex(-one, zero)
	case fits && four == n:
		return NewComplex(zero, side)
	case fits && four/3 == n && four%3 == 0:
		return NewComplex(zero, -side)
	}
	return unit[T](index, n, direction)
}

// isSmooth is true when n has no prime factor above 5.
func isSmooth(n int) bool {
	rest := n
	for _, p := range [3]int{2, 3, 5} {
		for rest > 1 && rest%p == 0 {
			rest /= p
		}
	}
	return rest <= 1
}

// radix is the radix of the first step for a length with factors 2, 3 and 5.
func radix(n int) int {
	for _, p := range [3]int{2, 3, 5} {
		if n%p == 0 {
			return p
		}
	}
	return 1
}

// bluesteinLen is the length of the power of two that Bluestein's method
// uses. The second result is false when it does not fit.
func bluesteinLen(n int) (int, bool) {
	if n <= 0 {
		return 0, false
	}
	v, ok := mulInt(n, 2)
	if !ok {
		return 0, false
	}
	v--
	p := 1
	for p < v {
		if p > maxInt/2 {
			return 0, false
		}
		p *= 2
	}
	return p, true
}

// fillRoots fills table with the n roots root(i, n, direction).
func fillRoots[T Float](table []Complex[T], direction Direction) {
	n := len(table)
	for i := range table {
		table[i] = root[T](i, n, direction)
	}
}

// smooth is the transform, not scaled, of a length with factors 2, 3 and 5.
// out has length n. table holds fillRoots of length n for the same direction.
// The value of root(i, k, direction) for a divisor k of n is the table item
// i*n/k: the same fraction gives the same bits.
func smooth[T Float](src source[T], n int, out []Complex[T], table []Complex[T]) {
	smoothLevel(src, n, out, table, 1)
}

// smoothLevel is one level of smooth; step is the table length divided by n.
func smoothLevel[T Float](src source[T], n int, out []Complex[T], table []Complex[T], step int) {
	r := radix(n)
	if r == 1 {
		if len(out) > 0 {
			out[0] = src.at(0)
		}
		return
	}
	m := n / r
	for j := 0; j*m < len(out) && (j+1)*m <= len(out); j++ {
		sub := source[T]{get: src.get, offset: src.offset + j*src.stride, stride: src.stride * r}
		smoothLevel(sub, m, out[j*m:(j+1)*m], table, step*r)
	}
	combine(out, m, r, table, step)
}

// tableAt is the table item index, or zero when it is outside.
func tableAt[T Float](table []Complex[T], index int) Complex[T] {
	if index < 0 || index >= len(table) {
		return Complex[T]{}
	}
	return table[index]
}

// outAt is the item index of out, or zero when it is outside.
func outAt[T Float](out []Complex[T], index int) Complex[T] { return tableAt(out, index) }

// combine is the butterflies that join r transforms of length m.
func combine[T Float](out []Complex[T], m, r int, table []Complex[T], step int) {
	for k := 0; k < m; k++ {
		var t [5]Complex[T]
		for j := 0; j < r; j++ {
			t[j] = outAt(out, j*m+k).Mul(tableAt(table, j*k*step))
		}
		for q := 0; q < r; q++ {
			var sum Complex[T]
			for j := 0; j < r; j++ {
				sum = sum.Add(t[j].Mul(tableAt(table, ((j*q)%r)*m*step)))
			}
			if q*m+k < len(out) {
				out[q*m+k] = sum
			}
		}
	}
}

// chirp is e^(-+i pi j^2 / n); j^2 is reduced modulo 2 n first.
func chirp[T Float](j, n int, direction Direction) Complex[T] {
	wide := toU64(j)
	period := toU64(2 * n)
	return root[T](toInt(wide*wide%period), 2*n, direction)
}

// flip is the opposite direction.
func flip(direction Direction) Direction {
	if direction == DirectionForward {
		return DirectionInverse
	}
	return DirectionForward
}

// bluestein is the transform, not scaled, of any length by Bluestein's
// method. work has 4 m items, with m from bluesteinLen.
func bluestein[T Float](
	src source[T], n int, direction Direction, out []Complex[T], work []Complex[T],
) error {
	m, fits := bluesteinLen(n)
	expected := maxInt
	if fits {
		expected = satMul(m, 4)
	}
	if !fits || len(work) < expected {
		return &LengthError{Name: "scratch", Expected: expected, Found: len(work)}
	}
	p, q, r, table := work[:m], work[m:2*m], work[2*m:3*m], work[3*m:4*m]
	for j := range p {
		if j < n {
			p[j] = src.at(j).Mul(chirp[T](j, n, direction))
		} else {
			p[j] = Complex[T]{}
		}
	}
	get := func(i int) Complex[T] { return p[i] }
	fillRoots(table, direction)
	smooth(newSource(get), m, q, table)
	clear(p)
	for j := 0; j < n; j++ {
		c := chirp[T](j, n, direction)
		c = NewComplex(c.Re, -c.Im)
		p[j] = c
		p[(m-j)%m] = c
	}
	smooth(newSource(get), m, r, table)
	for i := range q {
		q[i] = q[i].Mul(r[i])
	}
	getQ := func(i int) Complex[T] { return q[i] }
	fillRoots(table, flip(direction))
	smooth(newSource(getQ), m, p, table)
	scale := NewComplex(1/realOf[T](m), 0)
	for k := range out {
		if k >= len(p) {
			break
		}
		out[k] = p[k].Mul(scale).Mul(chirp[T](k, n, direction))
	}
	return nil
}
