      PROGRAM K2BDR
C     Auto-generated bit-exact parity driver for K2B (Rusty Etch).
      CHARACTER*1 A_K(2048)
      INTEGER A_B(2048)
      INTEGER A_N
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         A_K(IDX_K) = ' '
  101 CONTINUE
      A_K(1) = 'A'
      A_K(2) = 'A'
      A_K(3) = 'A'
      A_K(4) = 'A'
      A_K(5) = 'A'
      A_K(6) = 'A'
      A_K(7) = 'A'
      A_K(8) = 'A'
      A_K(9) = 'A'
      A_K(10) = 'A'
      A_K(11) = 'A'
      A_K(12) = 'A'
      A_K(13) = 'A'
      A_K(14) = 'A'
      A_K(15) = 'A'
      A_K(16) = 'A'
      A_K(17) = 'A'
      A_K(18) = 'A'
      A_K(19) = 'A'
      A_K(20) = 'A'
      A_K(21) = 'A'
      A_K(22) = 'A'
      A_K(23) = 'A'
      A_K(24) = 'A'
      A_K(25) = 'A'
      A_K(26) = 'A'
      A_K(27) = 'A'
      A_K(28) = 'A'
      A_K(29) = 'A'
      A_K(30) = 'A'
      A_K(31) = 'A'
      A_K(32) = 'A'
      DO 102 IDX_K = 1, 2048
         A_B(IDX_K) = 0
  102 CONTINUE
      A_B(1) = 1
      A_B(2) = 2
      A_B(3) = 3
      A_B(4) = 4
      A_B(5) = 1
      A_B(6) = 2
      A_B(7) = 3
      A_B(8) = 4
      A_B(9) = 1
      A_B(10) = 2
      A_B(11) = 3
      A_B(12) = 4
      A_B(13) = 1
      A_B(14) = 2
      A_B(15) = 3
      A_B(16) = 4
      A_B(17) = 1
      A_B(18) = 2
      A_B(19) = 3
      A_B(20) = 4
      A_B(21) = 1
      A_B(22) = 2
      A_B(23) = 3
      A_B(24) = 4
      A_B(25) = 1
      A_B(26) = 2
      A_B(27) = 3
      A_B(28) = 4
      A_B(29) = 1
      A_B(30) = 2
      A_B(31) = 3
      A_B(32) = 4
      A_N = 4
      CALL K2B(A_K, A_B, A_N)
      WRITE (6, 900) 1
      DO 103 IDX_K = 1, 2048
         IF (A_K(IDX_K) .NE. ' ') THEN
            WRITE (6, 905) 'K', IDX_K, A_K(IDX_K)
         END IF
  103 CONTINUE
      DO 104 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 2 ----
      DO 105 IDX_K = 1, 2048
         A_K(IDX_K) = ' '
  105 CONTINUE
      A_K(1) = 'A'
      A_K(2) = 'A'
      A_K(3) = 'A'
      A_K(4) = 'A'
      A_K(5) = 'A'
      A_K(6) = 'A'
      A_K(7) = 'A'
      A_K(8) = 'A'
      A_K(9) = 'A'
      A_K(10) = 'A'
      A_K(11) = 'A'
      A_K(12) = 'A'
      A_K(13) = 'A'
      A_K(14) = 'A'
      A_K(15) = 'A'
      A_K(16) = 'A'
      A_K(17) = 'A'
      A_K(18) = 'A'
      A_K(19) = 'A'
      A_K(20) = 'A'
      A_K(21) = 'A'
      A_K(22) = 'A'
      A_K(23) = 'A'
      A_K(24) = 'A'
      A_K(25) = 'A'
      A_K(26) = 'A'
      A_K(27) = 'A'
      A_K(28) = 'A'
      A_K(29) = 'A'
      A_K(30) = 'A'
      A_K(31) = 'A'
      A_K(32) = 'A'
      DO 106 IDX_K = 1, 2048
         A_B(IDX_K) = 0
  106 CONTINUE
      A_B(1) = 4
      A_B(2) = 1
      A_B(3) = 2
      A_B(4) = 3
      A_B(5) = 4
      A_B(6) = 1
      A_B(7) = 2
      A_B(8) = 3
      A_B(9) = 4
      A_B(10) = 1
      A_B(11) = 2
      A_B(12) = 3
      A_B(13) = 4
      A_B(14) = 1
      A_B(15) = 2
      A_B(16) = 3
      A_B(17) = 4
      A_B(18) = 1
      A_B(19) = 2
      A_B(20) = 3
      A_B(21) = 4
      A_B(22) = 1
      A_B(23) = 2
      A_B(24) = 3
      A_B(25) = 4
      A_B(26) = 1
      A_B(27) = 2
      A_B(28) = 3
      A_B(29) = 4
      A_B(30) = 1
      A_B(31) = 2
      A_B(32) = 3
      A_N = 3
      CALL K2B(A_K, A_B, A_N)
      WRITE (6, 900) 2
      DO 107 IDX_K = 1, 2048
         IF (A_K(IDX_K) .NE. ' ') THEN
            WRITE (6, 905) 'K', IDX_K, A_K(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 3 ----
      DO 109 IDX_K = 1, 2048
         A_K(IDX_K) = ' '
  109 CONTINUE
      A_K(1) = 'A'
      A_K(2) = 'A'
      A_K(3) = 'A'
      A_K(4) = 'A'
      A_K(5) = 'A'
      A_K(6) = 'A'
      A_K(7) = 'A'
      A_K(8) = 'A'
      A_K(9) = 'A'
      A_K(10) = 'A'
      A_K(11) = 'A'
      A_K(12) = 'A'
      A_K(13) = 'A'
      A_K(14) = 'A'
      A_K(15) = 'A'
      A_K(16) = 'A'
      A_K(17) = 'A'
      A_K(18) = 'A'
      A_K(19) = 'A'
      A_K(20) = 'A'
      A_K(21) = 'A'
      A_K(22) = 'A'
      A_K(23) = 'A'
      A_K(24) = 'A'
      A_K(25) = 'A'
      A_K(26) = 'A'
      A_K(27) = 'A'
      A_K(28) = 'A'
      A_K(29) = 'A'
      A_K(30) = 'A'
      A_K(31) = 'A'
      A_K(32) = 'A'
      DO 110 IDX_K = 1, 2048
         A_B(IDX_K) = 0
  110 CONTINUE
      A_B(1) = 3
      A_B(2) = 4
      A_B(3) = 1
      A_B(4) = 2
      A_B(5) = 3
      A_B(6) = 4
      A_B(7) = 1
      A_B(8) = 2
      A_B(9) = 3
      A_B(10) = 4
      A_B(11) = 1
      A_B(12) = 2
      A_B(13) = 3
      A_B(14) = 4
      A_B(15) = 1
      A_B(16) = 2
      A_B(17) = 3
      A_B(18) = 4
      A_B(19) = 1
      A_B(20) = 2
      A_B(21) = 3
      A_B(22) = 4
      A_B(23) = 1
      A_B(24) = 2
      A_B(25) = 3
      A_B(26) = 4
      A_B(27) = 1
      A_B(28) = 2
      A_B(29) = 3
      A_B(30) = 4
      A_B(31) = 1
      A_B(32) = 2
      A_N = 6
      CALL K2B(A_K, A_B, A_N)
      WRITE (6, 900) 3
      DO 111 IDX_K = 1, 2048
         IF (A_K(IDX_K) .NE. ' ') THEN
            WRITE (6, 905) 'K', IDX_K, A_K(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  112 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
