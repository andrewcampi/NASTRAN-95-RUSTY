      PROGRAM SAXBDR
C     Auto-generated bit-exact parity driver for SAXB (Rusty Etch).
      REAL A_A(3)
      REAL A_B(3)
      REAL A_C(3)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_A(IDX_K) = 0.0E0
  101 CONTINUE
      A_A(1) = -3.250000E0
      A_A(2) = 0.750000E0
      A_A(3) = -1.500000E0
      DO 102 IDX_K = 1, 3
         A_B(IDX_K) = 0.0E0
  102 CONTINUE
      A_B(1) = 0.500000E0
      A_B(2) = 3.000000E0
      A_B(3) = 0.500000E0
      DO 103 IDX_K = 1, 3
         A_C(IDX_K) = 0.0E0
  103 CONTINUE
      A_C(1) = 2.000000E0
      A_C(2) = -3.250000E0
      A_C(3) = 2.750000E0
      CALL SAXB(A_A, A_B, A_C)
      WRITE (6, 900) 1
      WRITE (6, 908) 'C', 1, A_C(1)
      WRITE (6, 908) 'C', 2, A_C(2)
      WRITE (6, 908) 'C', 3, A_C(3)
C     ---- CASE 2 ----
      DO 104 IDX_K = 1, 3
         A_A(IDX_K) = 0.0E0
  104 CONTINUE
      A_A(1) = 0.000000E0
      A_A(2) = 0.000000E0
      A_A(3) = 0.000000E0
      DO 105 IDX_K = 1, 3
         A_B(IDX_K) = 0.0E0
  105 CONTINUE
      A_B(1) = 0.000000E0
      A_B(2) = 0.000000E0
      A_B(3) = 0.000000E0
      DO 106 IDX_K = 1, 3
         A_C(IDX_K) = 0.0E0
  106 CONTINUE
      A_C(1) = 0.000000E0
      A_C(2) = 0.000000E0
      A_C(3) = 0.000000E0
      CALL SAXB(A_A, A_B, A_C)
      WRITE (6, 900) 2
      WRITE (6, 908) 'C', 1, A_C(1)
      WRITE (6, 908) 'C', 2, A_C(2)
      WRITE (6, 908) 'C', 3, A_C(3)
C     ---- CASE 3 ----
      DO 107 IDX_K = 1, 3
         A_A(IDX_K) = 0.0E0
  107 CONTINUE
      A_A(1) = 1.000000E0
      A_A(2) = -1.500000E0
      A_A(3) = 2.250000E0
      DO 108 IDX_K = 1, 3
         A_B(IDX_K) = 0.0E0
  108 CONTINUE
      A_B(1) = 3.000000E0
      A_B(2) = -0.500000E0
      A_B(3) = 3.500000E0
      DO 109 IDX_K = 1, 3
         A_C(IDX_K) = 0.0E0
  109 CONTINUE
      A_C(1) = -3.750000E0
      A_C(2) = -2.750000E0
      A_C(3) = 2.500000E0
      CALL SAXB(A_A, A_B, A_C)
      WRITE (6, 900) 3
      WRITE (6, 908) 'C', 1, A_C(1)
      WRITE (6, 908) 'C', 2, A_C(2)
      WRITE (6, 908) 'C', 3, A_C(3)
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
