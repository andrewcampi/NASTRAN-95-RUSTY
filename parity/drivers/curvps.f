      PROGRAM CURVDR
C     Auto-generated bit-exact parity driver for CURVPS (Rusty Etch).
      REAL A_SIGS(3)
      REAL A_PRIN(4)
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_SIGS(IDX_K) = 0.0E0
  101 CONTINUE
      A_SIGS(1) = 2.500000E0
      A_SIGS(2) = -2.750000E0
      A_SIGS(3) = 1.000000E0
      DO 102 IDX_K = 1, 4
         A_PRIN(IDX_K) = 0.0E0
  102 CONTINUE
      A_PRIN(1) = 2.500000E0
      A_PRIN(2) = -3.250000E0
      A_PRIN(3) = 2.000000E0
      A_PRIN(4) = 1.000000E0
      CALL CURVPS(A_SIGS, A_PRIN)
      WRITE (6, 900) 1
      WRITE (6, 908) 'PRIN', 1, A_PRIN(1)
      WRITE (6, 908) 'PRIN', 2, A_PRIN(2)
      WRITE (6, 908) 'PRIN', 3, A_PRIN(3)
      WRITE (6, 908) 'PRIN', 4, A_PRIN(4)
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 3
         A_SIGS(IDX_K) = 0.0E0
  103 CONTINUE
      A_SIGS(1) = 0.000000E0
      A_SIGS(2) = 0.000000E0
      A_SIGS(3) = 0.000000E0
      DO 104 IDX_K = 1, 4
         A_PRIN(IDX_K) = 0.0E0
  104 CONTINUE
      A_PRIN(1) = 0.000000E0
      A_PRIN(2) = 0.000000E0
      A_PRIN(3) = 0.000000E0
      A_PRIN(4) = 2.250000E0
      CALL CURVPS(A_SIGS, A_PRIN)
      WRITE (6, 900) 2
      WRITE (6, 908) 'PRIN', 1, A_PRIN(1)
      WRITE (6, 908) 'PRIN', 2, A_PRIN(2)
      WRITE (6, 908) 'PRIN', 3, A_PRIN(3)
      WRITE (6, 908) 'PRIN', 4, A_PRIN(4)
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 3
         A_SIGS(IDX_K) = 0.0E0
  105 CONTINUE
      A_SIGS(1) = -1.500000E0
      A_SIGS(2) = 2.750000E0
      A_SIGS(3) = -2.750000E0
      DO 106 IDX_K = 1, 4
         A_PRIN(IDX_K) = 0.0E0
  106 CONTINUE
      A_PRIN(1) = -0.250000E0
      A_PRIN(2) = -0.500000E0
      A_PRIN(3) = -0.500000E0
      A_PRIN(4) = -3.750000E0
      CALL CURVPS(A_SIGS, A_PRIN)
      WRITE (6, 900) 3
      WRITE (6, 908) 'PRIN', 1, A_PRIN(1)
      WRITE (6, 908) 'PRIN', 2, A_PRIN(2)
      WRITE (6, 908) 'PRIN', 3, A_PRIN(3)
      WRITE (6, 908) 'PRIN', 4, A_PRIN(4)
      STOP
  900 FORMAT ('CASE ', I2)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
