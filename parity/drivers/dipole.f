      PROGRAM DIPODR
C     Auto-generated bit-exact parity driver for DIPOLE (Rusty Etch).
      REAL A_BUF(50)
      INTEGER A_IBUF(50)
      REAL A_XX
      REAL A_YY
      REAL A_ZZ
      REAL A_HC1
      REAL A_HC2
      REAL A_HC3
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 50
         A_BUF(IDX_K) = 0.0E0
  101 CONTINUE
      A_BUF(1) = -1.000000E0
      A_BUF(2) = 3.500000E0
      A_BUF(3) = -1.000000E0
      A_BUF(4) = 0.750000E0
      A_BUF(5) = -3.000000E0
      A_BUF(6) = 1.750000E0
      A_BUF(7) = 1.500000E0
      A_BUF(8) = -1.500000E0
      A_BUF(9) = 0.500000E0
      A_BUF(10) = -1.250000E0
      A_BUF(11) = 2.750000E0
      A_BUF(12) = 0.750000E0
      A_BUF(13) = 0.500000E0
      A_BUF(14) = 2.250000E0
      A_BUF(15) = 2.500000E0
      A_BUF(16) = -1.250000E0
      A_BUF(17) = 2.750000E0
      A_BUF(18) = 1.500000E0
      A_BUF(19) = -1.250000E0
      A_BUF(20) = -3.000000E0
      A_BUF(21) = 1.250000E0
      A_BUF(22) = 3.000000E0
      A_BUF(23) = 3.750000E0
      A_BUF(24) = 2.250000E0
      A_BUF(25) = 2.000000E0
      A_BUF(26) = 0.500000E0
      A_BUF(27) = 3.000000E0
      A_BUF(28) = 1.250000E0
      A_BUF(29) = -3.750000E0
      A_BUF(30) = 3.750000E0
      A_BUF(31) = 0.750000E0
      A_BUF(32) = 1.750000E0
      DO 102 IDX_K = 1, 50
         A_IBUF(IDX_K) = 0
  102 CONTINUE
      A_IBUF(1) = 7
      A_IBUF(2) = -1
      A_IBUF(3) = -3
      A_IBUF(4) = -10
      A_IBUF(5) = 7
      A_IBUF(6) = -6
      A_IBUF(7) = 7
      A_IBUF(8) = 10
      A_IBUF(9) = -8
      A_IBUF(10) = 14
      A_IBUF(11) = -6
      A_IBUF(12) = -7
      A_IBUF(13) = 19
      A_IBUF(14) = -1
      A_IBUF(15) = -4
      A_IBUF(16) = -4
      A_IBUF(17) = 17
      A_IBUF(18) = 15
      A_IBUF(19) = 7
      A_IBUF(20) = 20
      A_IBUF(21) = -7
      A_IBUF(22) = -2
      A_IBUF(23) = 6
      A_IBUF(24) = 5
      A_IBUF(25) = 17
      A_IBUF(26) = 12
      A_IBUF(27) = 4
      A_IBUF(28) = 16
      A_IBUF(29) = -5
      A_IBUF(30) = 0
      A_IBUF(31) = 12
      A_IBUF(32) = 11
      A_XX = -2.750000E0
      A_YY = 3.500000E0
      A_ZZ = -3.500000E0
      A_HC1 = -2.750000E0
      A_HC2 = -3.750000E0
      A_HC3 = 2.750000E0
      CALL DIPOLE(A_BUF, A_IBUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 1
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 50
         A_BUF(IDX_K) = 0.0E0
  103 CONTINUE
      A_BUF(1) = 0.000000E0
      A_BUF(2) = 0.000000E0
      A_BUF(3) = 0.000000E0
      A_BUF(4) = -1.000000E0
      A_BUF(5) = 2.000000E0
      A_BUF(6) = -1.000000E0
      A_BUF(7) = 0.000000E0
      A_BUF(8) = 0.500000E0
      A_BUF(9) = 0.750000E0
      A_BUF(10) = 3.250000E0
      A_BUF(11) = -3.750000E0
      A_BUF(12) = -1.250000E0
      A_BUF(13) = -0.500000E0
      A_BUF(14) = -1.250000E0
      A_BUF(15) = 2.500000E0
      A_BUF(16) = -1.250000E0
      A_BUF(17) = -2.250000E0
      A_BUF(18) = 2.750000E0
      A_BUF(19) = 2.500000E0
      A_BUF(20) = -1.750000E0
      A_BUF(21) = 2.000000E0
      A_BUF(22) = -2.750000E0
      A_BUF(23) = -3.250000E0
      A_BUF(24) = -1.000000E0
      A_BUF(25) = 1.250000E0
      A_BUF(26) = -0.750000E0
      A_BUF(27) = 2.500000E0
      A_BUF(28) = 2.500000E0
      A_BUF(29) = 1.500000E0
      A_BUF(30) = 0.500000E0
      A_BUF(31) = 1.250000E0
      A_BUF(32) = -3.250000E0
      DO 104 IDX_K = 1, 50
         A_IBUF(IDX_K) = 0
  104 CONTINUE
      A_IBUF(1) = -5
      A_IBUF(2) = -3
      A_IBUF(3) = 20
      A_IBUF(4) = 17
      A_IBUF(5) = 4
      A_IBUF(6) = 17
      A_IBUF(7) = 4
      A_IBUF(8) = 15
      A_IBUF(9) = 1
      A_IBUF(10) = 8
      A_IBUF(11) = 14
      A_IBUF(12) = 10
      A_IBUF(13) = 7
      A_IBUF(14) = 14
      A_IBUF(15) = -5
      A_IBUF(16) = -6
      A_IBUF(17) = 11
      A_IBUF(18) = 5
      A_IBUF(19) = 1
      A_IBUF(20) = -8
      A_IBUF(21) = -2
      A_IBUF(22) = 19
      A_IBUF(23) = 7
      A_IBUF(24) = -8
      A_IBUF(25) = 4
      A_IBUF(26) = 1
      A_IBUF(27) = -6
      A_IBUF(28) = -2
      A_IBUF(29) = -10
      A_IBUF(30) = 5
      A_IBUF(31) = 0
      A_IBUF(32) = 12
      A_XX = 0.000000E0
      A_YY = 0.000000E0
      A_ZZ = 0.000000E0
      A_HC1 = 0.000000E0
      A_HC2 = 0.000000E0
      A_HC3 = 0.000000E0
      CALL DIPOLE(A_BUF, A_IBUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 2
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 50
         A_BUF(IDX_K) = 0.0E0
  105 CONTINUE
      A_BUF(1) = -2.000000E0
      A_BUF(2) = 1.250000E0
      A_BUF(3) = 2.500000E0
      A_BUF(4) = 0.750000E0
      A_BUF(5) = 1.750000E0
      A_BUF(6) = 3.250000E0
      A_BUF(7) = -0.500000E0
      A_BUF(8) = -0.250000E0
      A_BUF(9) = 2.000000E0
      A_BUF(10) = 1.250000E0
      A_BUF(11) = 3.250000E0
      A_BUF(12) = 2.250000E0
      A_BUF(13) = 0.500000E0
      A_BUF(14) = -2.750000E0
      A_BUF(15) = -1.000000E0
      A_BUF(16) = 1.000000E0
      A_BUF(17) = 2.000000E0
      A_BUF(18) = -2.250000E0
      A_BUF(19) = 0.750000E0
      A_BUF(20) = -3.250000E0
      A_BUF(21) = -2.250000E0
      A_BUF(22) = 3.250000E0
      A_BUF(23) = 2.500000E0
      A_BUF(24) = -1.250000E0
      A_BUF(25) = -2.250000E0
      A_BUF(26) = 3.000000E0
      A_BUF(27) = -0.250000E0
      A_BUF(28) = 2.500000E0
      A_BUF(29) = -1.500000E0
      A_BUF(30) = 3.500000E0
      A_BUF(31) = -0.250000E0
      A_BUF(32) = 1.750000E0
      DO 106 IDX_K = 1, 50
         A_IBUF(IDX_K) = 0
  106 CONTINUE
      A_IBUF(1) = 9
      A_IBUF(2) = 12
      A_IBUF(3) = 5
      A_IBUF(4) = -7
      A_IBUF(5) = -10
      A_IBUF(6) = 0
      A_IBUF(7) = 14
      A_IBUF(8) = 18
      A_IBUF(9) = 11
      A_IBUF(10) = -4
      A_IBUF(11) = 0
      A_IBUF(12) = 11
      A_IBUF(13) = -1
      A_IBUF(14) = 1
      A_IBUF(15) = 15
      A_IBUF(16) = 3
      A_IBUF(17) = 2
      A_IBUF(18) = -4
      A_IBUF(19) = 17
      A_IBUF(20) = -9
      A_IBUF(21) = 15
      A_IBUF(22) = 15
      A_IBUF(23) = -9
      A_IBUF(24) = 4
      A_IBUF(25) = -2
      A_IBUF(26) = 2
      A_IBUF(27) = 0
      A_IBUF(28) = -3
      A_IBUF(29) = 1
      A_IBUF(30) = 10
      A_IBUF(31) = 11
      A_IBUF(32) = -4
      A_XX = 3.250000E0
      A_YY = -1.250000E0
      A_ZZ = 2.250000E0
      A_HC1 = -2.500000E0
      A_HC2 = -3.250000E0
      A_HC3 = -1.750000E0
      CALL DIPOLE(A_BUF, A_IBUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 3
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
      STOP
  900 FORMAT ('CASE ', I2)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
