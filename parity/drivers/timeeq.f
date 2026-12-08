      PROGRAM TIMEDR
C     Auto-generated bit-exact parity driver for TIMEEQ (Rusty Etch).
      INTEGER CMN_NTIME(2048)
      COMMON /NTIME/ CMN_NTIME
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      REAL A_B
      REAL A_BBAR
      REAL A_C
      REAL A_CBAR
      REAL A_R
      INTEGER A_IENTRY
      INTEGER A_NCOL
      REAL A_TIM
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_NTIME(IDX_K) = 0
  101 CONTINUE
      CMN_NTIME(1) = 2
      CMN_NTIME(2) = 3
      CMN_NTIME(3) = 4
      CMN_NTIME(4) = 1
      CMN_NTIME(5) = 2
      CMN_NTIME(6) = 3
      CMN_NTIME(7) = 4
      CMN_NTIME(8) = 1
      CMN_NTIME(9) = 2
      CMN_NTIME(10) = 3
      CMN_NTIME(11) = 4
      CMN_NTIME(12) = 1
      CMN_NTIME(13) = 2
      CMN_NTIME(14) = 3
      CMN_NTIME(15) = 4
      CMN_NTIME(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  102 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 30030011
      CMN_SYSTEM(47) = 40060022
      CMN_SYSTEM(48) = 50090030
      CMN_SYSTEM(49) = 20120041
      CMN_SYSTEM(50) = 30150002
      CMN_SYSTEM(51) = 40180010
      CMN_SYSTEM(52) = 50210021
      CMN_SYSTEM(53) = 20240032
      CMN_SYSTEM(54) = 30270040
      A_B = 2.500000E0
      A_BBAR = 2.000000E0
      A_C = 0.500000E0
      A_CBAR = 2.250000E0
      A_R = 1.500000E0
      A_IENTRY = 2
      A_NCOL = 1
      A_TIM = 0.500000E0
      CALL TIMEEQ(A_B, A_BBAR, A_C, A_CBAR, A_R, A_IENTRY, A_NCOL, A_TIM)
      WRITE (6, 900) 1
      WRITE (6, 908) 'TIM', 1, A_TIM
      DO 103 IDX_K = 1, 2048
         IF (CMN_NTIME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NTIME', IDX_K, CMN_NTIME(IDX_K)
         END IF
  103 CONTINUE
      DO 104 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 2 ----
      DO 105 IDX_K = 1, 2048
         CMN_NTIME(IDX_K) = 0
  105 CONTINUE
      CMN_NTIME(1) = 1
      CMN_NTIME(2) = 2
      CMN_NTIME(3) = 3
      CMN_NTIME(4) = 4
      CMN_NTIME(5) = 1
      CMN_NTIME(6) = 2
      CMN_NTIME(7) = 3
      CMN_NTIME(8) = 4
      CMN_NTIME(9) = 1
      CMN_NTIME(10) = 2
      CMN_NTIME(11) = 3
      CMN_NTIME(12) = 4
      CMN_NTIME(13) = 1
      CMN_NTIME(14) = 2
      CMN_NTIME(15) = 3
      CMN_NTIME(16) = 4
      DO 106 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  106 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 40030021
      CMN_SYSTEM(47) = 50060032
      CMN_SYSTEM(48) = 20090040
      CMN_SYSTEM(49) = 30120001
      CMN_SYSTEM(50) = 40150012
      CMN_SYSTEM(51) = 50180020
      CMN_SYSTEM(52) = 20210031
      CMN_SYSTEM(53) = 30240042
      CMN_SYSTEM(54) = 40270000
      A_B = -2.750000E0
      A_BBAR = -1.500000E0
      A_C = 1.750000E0
      A_CBAR = -1.000000E0
      A_R = -2.250000E0
      A_IENTRY = 0
      A_NCOL = 2
      A_TIM = 3.250000E0
      CALL TIMEEQ(A_B, A_BBAR, A_C, A_CBAR, A_R, A_IENTRY, A_NCOL, A_TIM)
      WRITE (6, 900) 2
      WRITE (6, 908) 'TIM', 1, A_TIM
      DO 107 IDX_K = 1, 2048
         IF (CMN_NTIME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NTIME', IDX_K, CMN_NTIME(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 3 ----
      DO 109 IDX_K = 1, 2048
         CMN_NTIME(IDX_K) = 0
  109 CONTINUE
      CMN_NTIME(1) = 4
      CMN_NTIME(2) = 1
      CMN_NTIME(3) = 2
      CMN_NTIME(4) = 3
      CMN_NTIME(5) = 4
      CMN_NTIME(6) = 1
      CMN_NTIME(7) = 2
      CMN_NTIME(8) = 3
      CMN_NTIME(9) = 4
      CMN_NTIME(10) = 1
      CMN_NTIME(11) = 2
      CMN_NTIME(12) = 3
      CMN_NTIME(13) = 4
      CMN_NTIME(14) = 1
      CMN_NTIME(15) = 2
      CMN_NTIME(16) = 3
      DO 110 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  110 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 50030031
      CMN_SYSTEM(47) = 20060042
      CMN_SYSTEM(48) = 30090000
      CMN_SYSTEM(49) = 40120011
      CMN_SYSTEM(50) = 50150022
      CMN_SYSTEM(51) = 20180030
      CMN_SYSTEM(52) = 30210041
      CMN_SYSTEM(53) = 40240002
      CMN_SYSTEM(54) = 50270010
      A_B = -1.750000E0
      A_BBAR = 2.750000E0
      A_C = 3.750000E0
      A_CBAR = 3.500000E0
      A_R = -3.750000E0
      A_IENTRY = -2
      A_NCOL = 2
      A_TIM = -2.000000E0
      CALL TIMEEQ(A_B, A_BBAR, A_C, A_CBAR, A_R, A_IENTRY, A_NCOL, A_TIM)
      WRITE (6, 900) 3
      WRITE (6, 908) 'TIM', 1, A_TIM
      DO 111 IDX_K = 1, 2048
         IF (CMN_NTIME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NTIME', IDX_K, CMN_NTIME(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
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
